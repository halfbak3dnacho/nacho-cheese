//! The settings menu's new look, after VODKA's in-game settings panel: the
//! whole picture in the Nacho Sol colours (charred night, warm cream, queso
//! gold, salsa red), the tabs along the top, the rows of the tab on the
//! left and what the row picked does on the right. The rows, their values
//! and what changing them does are the menu's (`super::menu`); this file
//! says which tab and section a row is in, which rows are sliders, and how
//! it all looks. Sliders and tabs take the mouse (click, drag), the pad and
//! the keyboard.
//!
//! Painted on the processor with GDI (Bahnschrift and Verdana) into a
//! picture the size of the output only when something changes, and blended
//! over the game by each pixel's alpha (`larp_gpu::overlay`): the
//! background 20% see-through, the text and the controls solid. The layout
//! is that of a 1920 x 1080 reference, scaled and kept in a 16:9 area in
//! the middle. M switches to the classic panel; if the picture cannot be
//! painted the classic panel is shown instead.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use larp_game::settings::{Page, When};

use crate::modules::gameinput::mouse;

use super::State;
use super::lab;
use super::menu::{self, BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, UP};

/// Where the cursor is in the new look.
#[derive(Default)]
pub(super) struct Place {
    tab: usize,
    /// Per tab: the row picked (an index into the tab's rows).
    row: Vec<usize>,
    /// Per tab, the list's vertical offset in the 1920 × 1080 reference layout.
    scroll: Vec<f32>,
    /// Asking whether to reset the tab's options to their defaults.
    ask_reset: bool,
    /// Choosing a value of the row from its list (Enter opened it): the
    /// value the cursor is on.
    pub(super) choosing: Option<usize>,
    /// The last input came from a pad: its buttons are shown at the foot.
    pub(super) pad: bool,
    /// What the mouse pointer is over, from the last paint's layout.
    pub(super) hover: Option<Hover>,
    /// The slider the mouse holds down, if any.
    pub(super) drag: Option<Drag>,
    /// The mouse's left button as last read (rising edges are clicks).
    pub(super) button_down: bool,
    /// The last benchmark result already written to `logs` and noted:
    /// an id from `larp_gpu::overlay::perf::benchmark_last`.
    pub(super) bench_seen: u64,
}

/// Where the mouse pointer is, in the 1920 x 1080 reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Hover {
    Tab(usize),
    Row(Item),
    Slider(Item),
    Option(usize),
}

/// A slider the mouse holds down: its row and its track in the reference.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    item: Item,
    x0: f32,
    x1: f32,
}

/// A row of a tab: an option (an index into the state's) or the menu's style.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Item {
    Opt(usize),
    Style,
    Console,
    See,
    /// The size of the new look's text.
    Text,
    /// NVIDIA's shader heap.
    Heap,
    /// One of `super::extra::STARTS`.
    Start(usize),
    /// Writes every F10 setting to a shareable `.ini` (`super::share`).
    Export,
    /// Reads such a file, chosen in a dialog, and applies it.
    Import,
    /// The recommended settings for this PC, reviewed before anything changes
    /// (`super::recommend`).
    Recommend,
    /// Starts the game again (two presses).
    Restart,
    /// Keyboard driving.
    KeyboardDriving,
    /// Runs the 10-second frame-time benchmark (`larp_gpu::overlay::perf`).
    Bench,
    /// Writes the layer diagnostics report under `logs\`.
    Diag,
    /// A Nacho Lab live performance profile button (`lab::PROFILE_KEYS` index).
    Profile(usize),
    /// Puts back the settings captured before the first profile was applied.
    ProfileRestore,
    /// The opt-in switch that shows the Nacho Lab and untested Advanced tabs at once.
    Lab,
    /// Closes the game as a window close does: the title is suspended (and
    /// saves) first.
    Exit,
}

struct Section {
    title: &'static str,
    items: Vec<Item>,
}

struct Tab {
    name: &'static str,
    sections: Vec<Section>,
}

/// The tested options' places: tab, then its sections and their keys. A
/// key that is not an option is passed over; `*style` is the menu's style,
/// `+` names a start option (`super::extra`), `*` the menu's own rows.
const LAYOUT: &[(&str, &[(&str, &[&str])])] = &[
    (
        "look.tab.display",
        &[
            ("look.section.output", &["*console", "+display_mode", "resolution", "frame_rate", "sync_interval", "+stretch"]),
            ("look.section.image", &["gamma", "exposure"]),
            ("look.section.hdr", &["hdr", "hdr_paper_white", "hdr_peak_nits"]),
            ("look.section.effects", &["vignette", "film_grain", "lens_flares"]),
            (
                "look.section.fov",
                &["first_person", "fov_third_on_foot", "fov_third_vehicle", "fov_first_on_foot", "fov_first_vehicle"],
            ),
            ("look.section.language", &["language"]),
            ("look.section.weather", &["weather_fix"]),
            ("look.section.menu", &["*style", "*see", "*text", "*export", "*import", "*recommend", "*lab", "*restart"]),
        ],
    ),
    (
        "look.tab.graphics",
        &[
            ("look.section.upscaler", &["upscaler", "upscaler_mode", "upscaler_sharpening"]),
            ("look.section.detail", &["scaling_mode", "taa", "texture_detail", "+graphics_preset"]),
            ("look.section.generation", &["frame_generation", "frame_generator", "+fg_backend", "+mfg_unlocker"]),
            ("look.section.latency", &["reflex", "antilag2"]),
            ("look.section.blur", &["motion_blur", "motion_blur_limit", "motion_blur_scale"]),
        ],
    ),
    (
        "look.tab.controls",
        &[
            ("look.section.mouse", &["+sensitivity", "+invert_y", "+wheel_invert"]),
            ("look.section.camera", &["+vehicle_auto_center"]),
            ("look.section.vehicle", &["*keyboard_driving"]),
            (
                "look.section.pad",
                &["+controls", "+prompts", "+ds_triggers", "+ds_trigger_strength", "+ds_lightbar", "+ds_haptics", "+haptics_gain"],
            ),
        ],
    ),
    (
        "look.tab.hud",
        &[
            ("look.section.indicators", &["+advisor"]),
            (
                "look.section.panels",
                &[
                    "hud_placement",
                    "hud_scale",
                    "+panel_shown",
                    "+perf_overlay",
                    "+panel_scale",
                    "+panel_corner",
                    "+panel_opacity",
                    "+panel_color",
                ],
            ),
            ("look.section.panel_small", &["+panel_small_detail"]),
        ],
    ),
    (
        "look.tab.memory",
        &[("look.section.memory", &["+stream_budget", "+card_budget", "*heap", "nvapi_cvv"])],
    ),
    (
        "look.tab.lab",
        &[
            (
                "look.section.profiles",
                &[
                    "*profile0",
                    "*profile1",
                    "*profile2",
                    "*profile3",
                    "*profile4",
                    "*profile5",
                    "*profile6",
                    "*profile7",
                    "*profile8",
                    "*profile9",
                    "*profilerestore",
                ],
            ),
            ("look.section.bench", &["*bench", "*diag"]),
        ],
    ),
];

/// The advanced tab's sections, by the untested options' keys: the section
/// title (a message key) of each.
const UNTESTED_TABS: [&str; 4] = ["look.tab.quality", "look.tab.shadows", "look.tab.textures", "look.tab.water"];

fn untested_tab(key: &str) -> usize {
    if key.contains("shadow") || key.starts_with("rt_") {
        1
    } else if key.starts_with("water") || key.starts_with("volumetrics") {
        3
    } else if key.starts_with("tex_")
        || key.contains("lod")
        || key.contains("texture")
        || key.contains("mip")
        || key.contains("cull")
        || key.contains("decoration")
        || key == "object_detail_distance"
    {
        2
    } else {
        0
    }
}

/// The tabs with the options there are, every option in one of them.
fn tabs(s: &State) -> Vec<Tab> {
    let find = |key: &str| s.opts.iter().position(|o| o.def.key == key);
    let mut placed = vec![false; s.opts.len()];
    let mut tabs: Vec<Tab> = LAYOUT
        .iter()
        .map(|(name, sections)| Tab {
            name,
            sections: sections
                .iter()
                .map(|(title, keys)| Section {
                    title,
                    items: keys
                        .iter()
                        .filter_map(|&k| {
                            if k == "*style" {
                                return Some(Item::Style);
                            }
                            if k == "*see" {
                                return Some(Item::See);
                            }
                            if k == "*text" {
                                return Some(Item::Text);
                            }
                            if k == "*heap" {
                                return Some(Item::Heap);
                            }
                            if k == "*recommend" {
                                return Some(Item::Recommend);
                            }
                            if k == "*restart" {
                                return Some(Item::Restart);
                            }
                            if k == "*export" {
                                return Some(Item::Export);
                            }
                            if k == "*import" {
                                return Some(Item::Import);
                            }
                            if k == "*bench" {
                                return Some(Item::Bench);
                            }
                            if k == "*diag" {
                                return Some(Item::Diag);
                            }
                            if k == "*lab" {
                                return Some(Item::Lab);
                            }
                            if k == "*profilerestore" {
                                return Some(Item::ProfileRestore);
                            }
                            if let Some(n) = k.strip_prefix("*profile") {
                                return n.parse::<usize>().ok().filter(|&n| n < lab::PROFILE_COUNT).map(Item::Profile);
                            }
                            if k == "*keyboard_driving" {
                                return Some(Item::KeyboardDriving);
                            }
                            if let Some(key) = k.strip_prefix('+') {
                                return super::extra::start(key).map(Item::Start);
                            }
                            if k == "*console" {
                                return Some(Item::Console);
                            }
                            let o = find(k).filter(|&o| s.opts[o].def.page == Page::Picture)?;
                            placed[o] = true;
                            // Sync interval is a developer setting (it took the title down on a frame reset):
                            // its row appears only while the Lab switch is on.
                            if k == "sync_interval" && !lab::enabled(s) {
                                return None;
                            }
                            Some(Item::Opt(o))
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    // Tested options this layout does not name: under "Other" in the first tab.
    let other: Vec<Item> = (0..s.opts.len())
        .filter(|&o| !placed[o] && s.opts[o].def.page == Page::Picture)
        .map(Item::Opt)
        .collect();
    tabs[0].sections.push(Section { title: "look.section.other", items: other });
    // Tested options, in a tab of their own.
    let tested: Vec<Item> = s
        .opts
        .iter()
        .enumerate()
        .filter(|(_, opt)| opt.def.page == Page::Tested)
        .map(|(o, _)| Item::Opt(o))
        .collect();
    // Untested options: the Advanced tab, in a section for each area.
    let mut untested: Vec<Vec<Item>> = vec![Vec::new(); UNTESTED_TABS.len()];
    for (o, opt) in s.opts.iter().enumerate() {
        if opt.def.page == Page::Untested {
            untested[untested_tab(opt.def.key)].push(Item::Opt(o));
        }
    }
    if !tested.is_empty() {
        tabs.push(Tab { name: "look.tab.tested", sections: vec![Section { title: "menu.page.tested", items: tested }] });
    }
    let advanced: Vec<Section> = UNTESTED_TABS
        .iter()
        .zip(untested)
        .filter(|(_, items)| !items.is_empty())
        .map(|(name, items)| Section { title: name, items })
        .collect();
    if !advanced.is_empty() {
        tabs.push(Tab { name: "look.tab.advanced", sections: advanced });
    }
    for t in &mut tabs {
        t.sections.retain(|s| !s.items.is_empty());
    }
    tabs.retain(|t| !t.sections.is_empty());
    // Developer / untested options are opt-in: without the Lab switch (or LARP_MENU_LAB) the lab and the
    // untested "Advanced" tab stay hidden.
    if !lab::enabled(s) {
        tabs.retain(|t| t.name != "look.tab.lab" && t.name != "look.tab.advanced");
    }
    // The Exit tab is last: a page of its own, with one row that ends the game.
    tabs.push(Tab {
        name: "look.tab.exit",
        sections: vec![Section { title: "", items: vec![Item::Exit] }],
    });
    tabs
}

fn rows(tab: &Tab) -> Vec<Item> {
    tab.sections.iter().flat_map(|s| s.items.iter().copied()).collect()
}

fn t(key: &str) -> &str {
    larp_core::i18n::text(key)
}

/// How many values a row has and the index of the one it has, in the order
/// the help lists them; none for a row whose value is not chosen here.
fn values_of(s: &State, item: &Item) -> Option<(usize, usize)> {
    match *item {
        Item::Opt(o) if s.opts[o].env.is_none() => {
            Some((s.opts[o].pick_count(), s.opts[o].pick_index(s.opts[o].wanted)))
        }
        Item::Style => Some((2, usize::from(menu::classic(s)))),
        Item::Text => Some((TEXTS.len(), TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0))),
        Item::Heap => {
            let now = super::extra::asked().or(super::extra::heap().flatten());
            Some((super::extra::HEAPS.len(), super::extra::HEAPS.iter().position(|&mb| Some(mb) == now).unwrap_or(0)))
        }
        Item::Start(i) if !super::extra::fixed(i) => Some((super::extra::STARTS[i].values.len(), super::extra::current(s, i))),
        Item::See => Some((menu::SEES.len(), menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(0))),
        Item::Console if !menu::console_fixed() => Some((2, usize::from(menu::series_s(s)))),
        Item::KeyboardDriving => Some((2, usize::from(mouse::keyboard_driving_wanted()))),
        Item::Lab => Some((2, usize::from(lab::enabled(s)))),
        _ => None,
    }
}

/// The row given its value `to`, an index as [`values_of`] counts.
fn set_to(s: &mut State, item: Item, to: usize) {
    match item {
        Item::Opt(o) => {
            let to = s.opts[o].pick_at(to);
            if s.opts[o].wanted != to {
                menu::change(s, o, to);
            }
        }
        Item::Style => {
            if (to == 1) != menu::classic(s) {
                menu::switch_style(s);
            }
        }
        Item::Text => menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0)),
        Item::Heap => {
            let mb = super::extra::HEAPS[to];
            let now = super::extra::asked().or(super::extra::heap().flatten());
            if Some(mb) != now && !super::extra::set_heap(mb) {
                s.menu.note = Some(t("look.heap.refused").to_owned());
            }
        }
        Item::Start(i) if super::extra::STARTS[i].key == "graphics_preset" => {
            // The preset row applies the performance preset or puts back what was there, as its keys do.
            if to == 0 {
                super::extra::apply_performance_preset(s);
            } else {
                super::extra::restore_performance_preset(s);
            }
        }
        Item::Start(i) => {
            if super::extra::current(s, i) != to {
                super::extra::set(s, i, to);
            }
        }
        Item::See => {
            if let Some(&to) = menu::SEES.get(to) {
                menu::set_see(s, to);
            }
        }
        Item::Console => {
            if (to == 1) != menu::series_s(s) {
                menu::switch_console(s);
            }
        }
        Item::KeyboardDriving => menu::set_keyboard_driving(s, to != 0),
        Item::Lab => lab::set_switch(s, to != 0),
        Item::Restart | Item::Exit | Item::Export | Item::Import | Item::Recommend | Item::Bench | Item::Diag
        | Item::Profile(_) | Item::ProfileRestore => {}
    }
}

/// The new look's share of a press: `act`, the actions pressed or repeating.
pub(super) fn act_on(s: &mut State, act: u32) {
    let tabs = tabs(s);
    let n = tabs.len();
    s.menu.look.row.resize(n, 0);
    s.menu.look.tab = s.menu.look.tab.min(n - 1);
    let tab = s.menu.look.tab;
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row[tab].min(list.len().saturating_sub(1));
    let armed = s.menu.note.as_deref() == Some(t("look.restart.again"));
    s.menu.note = None;
    // Reset the tab? Yes or no, nothing else.
    if s.menu.look.ask_reset {
        if act & CONFIRM != 0 {
            for item in &list {
                if let Item::Opt(o) = *item
                    && s.opts[o].env.is_none()
                {
                    menu::change(s, o, None);
                }
            }
            s.menu.look.ask_reset = false;
        } else if act & BACK != 0 {
            s.menu.look.ask_reset = false;
        }
        return;
    }
    // Choosing from the row's list: up and down move, Enter takes, back leaves.
    if let Some(k) = s.menu.look.choosing {
        let Some((n, _)) = list.get(at).and_then(|i| values_of(s, i)) else {
            s.menu.look.choosing = None;
            return;
        };
        if act & UP != 0 {
            s.menu.look.choosing = Some((k + n - 1) % n);
        } else if act & DOWN != 0 {
            s.menu.look.choosing = Some((k + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.look.choosing = None;
            set_to(s, list[at], k);
        } else if act & BACK != 0 {
            s.menu.look.choosing = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.look.row[tab] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.look.row[tab] = (at + 1) % list.len();
    } else if act & PREV_PAGE != 0 {
        s.menu.look.tab = (tab + n - 1) % n;
    } else if act & NEXT_PAGE != 0 {
        s.menu.look.tab = (tab + 1) % n;
    } else if act & RESET_ALL != 0 {
        s.menu.look.ask_reset = true;
    } else if act & CONFIRM != 0
        && let Some(&item) = list.get(at)
        && !item_is_slider(s, item)
        && let Some((n, now)) = values_of(s, &item)
        && n > 2
    {
        s.menu.look.choosing = Some(now);
    } else if act & (LEFT | RIGHT | CONFIRM | RESET) != 0 {
        let back = act & LEFT != 0;
        match list.get(at) {
            Some(Item::Export) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::export(s));
                }
            }
            Some(Item::Import) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::start_import(s));
                }
            }
            Some(Item::Recommend) => {
                if act & CONFIRM != 0 {
                    super::recommend::open(s, false);
                }
            }
            Some(Item::Restart) => {
                if act & CONFIRM != 0 {
                    if !armed {
                        s.menu.note = Some(t("look.restart.again").to_owned());
                    } else if !super::extra::restart() {
                        s.menu.note = Some(t("look.restart.failed").to_owned());
                    }
                }
            }
            Some(Item::Exit) => {
                if act & CONFIRM != 0 {
                    crate::modules::lifecycle::exit_game();
                }
            }
            Some(Item::Bench) => {
                if act & CONFIRM != 0 {
                    larp_gpu::overlay::perf::benchmark_start(10.0);
                    s.menu.note = Some(t("look.bench.started").to_owned());
                }
            }
            Some(Item::Diag) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(match write_diagnostics(s) {
                        Ok(path) => format!("{} {}", t("look.diag.saved"), path.display()),
                        Err(e) => format!("{} {e}", t("look.diag.failed")),
                    });
                }
            }
            Some(&Item::Profile(i)) => {
                if act & CONFIRM != 0 {
                    lab::apply(s, i);
                }
            }
            Some(&Item::ProfileRestore) => {
                if act & CONFIRM != 0 {
                    lab::restore(s);
                }
            }
            Some(Item::Style) => {
                if act & RESET == 0 || menu::classic(s) {
                    menu::switch_style(s);
                }
            }
            Some(Item::Text) => {
                let now = TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0);
                let n = TEXTS.len();
                let to = if act & RESET != 0 { 0 } else if back { (now + n - 1) % n } else { (now + 1) % n };
                menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0));
            }
            Some(Item::Heap) => {
                if act & RESET == 0 {
                    let now = super::extra::asked().or(super::extra::heap().flatten());
                    let to = match now {
                        Some(1024) if !back => 2048,
                        Some(2048) if back => 1024,
                        Some(mb @ (1024 | 2048)) => mb,
                        _ => if back { 2048 } else { 1024 },
                    };
                    if Some(to) != now && !super::extra::set_heap(to) {
                        s.menu.note = Some(t("look.heap.refused").to_owned());
                    }
                }
            }
            Some(&Item::Start(i)) if super::extra::STARTS[i].key == "graphics_preset" => {
                if act & CONFIRM != 0 {
                    super::extra::toggle_performance_preset(s);
                } else if act & RIGHT != 0 {
                    super::extra::apply_performance_preset(s);
                } else if act & (RESET | LEFT) != 0 {
                    super::extra::restore_performance_preset(s);
                }
            }
            Some(&Item::Start(i)) if super::extra::fixed(i) => {
                s.menu.note = Some(t("look.start.fixed").to_owned());
            }
            Some(&Item::Start(i)) if slider_start(&super::extra::STARTS[i].key) => {
                // A slider steps along its values in number order, and resets to its default.
                let order = start_order(&super::extra::STARTS[i]);
                let now = super::extra::current(s, i);
                let to = if act & RESET != 0 {
                    super::extra::default_index(i)
                } else {
                    // A slider stops at its ends; it does not wrap round.
                    let at = order.iter().position(|&raw| raw == now).unwrap_or(0);
                    order[if back { at.saturating_sub(1) } else { (at + 1).min(order.len() - 1) }]
                };
                if to != now {
                    super::extra::set(s, i, to);
                }
            }
            Some(&Item::Start(i)) => {
                let n = super::extra::STARTS[i].values.len();
                let now = super::extra::current(s, i);
                let to = if act & RESET != 0 { 0 } else if back { (now + n - 1) % n } else { (now + 1) % n };
                super::extra::set(s, i, to);
            }
            Some(Item::See) => {
                let now = menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(2);
                let count = menu::SEES.len();
                let to = if act & RESET != 0 {
                    menu::SEE_DEFAULT
                } else {
                    menu::SEES[if back { now.saturating_sub(1) } else { (now + 1).min(count - 1) }]
                };
                menu::set_see(s, to);
            }
            Some(Item::Console) if menu::console_fixed() => {
                s.menu.note = Some(t("look.console.cli").to_owned());
            }
            Some(Item::Console) => {
                if act & RESET == 0 || menu::series_s(s) {
                    menu::switch_console(s);
                }
            }
            Some(Item::KeyboardDriving) => {
                let now = usize::from(mouse::keyboard_driving_wanted());
                let to = if act & RESET != 0 { 0 } else { 1 - now };
                if to != now {
                    menu::set_keyboard_driving(s, to != 0);
                }
            }
            Some(Item::Lab) => {
                lab::toggle(s);
            }
            Some(&Item::Opt(o)) => match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
                Some(var) => s.menu.note = Some(larp_core::i18n::format("menu.note.fixed_by_env", &[&var])),
                None if act & RESET != 0 => menu::change(s, o, None),
                None if slider_opt(&s.opts[o]) => {
                    let count = s.opts[o].pick_count();
                    let now = s.opts[o].pick_index(s.opts[o].wanted);
                    // A slider stops at its ends; it does not wrap round.
                    let next = if back { now.saturating_sub(1) } else { (now + 1).min(count - 1) };
                    let to = s.opts[o].pick_at(next);
                    if s.opts[o].wanted != to {
                        menu::change(s, o, to);
                    }
                }
                None => {
                    let count = s.opts[o].pick_count();
                    let now = s.opts[o].pick_index(s.opts[o].wanted);
                    let next = if back { (now + count - 1) % count } else { (now + 1) % count };
                    let to = s.opts[o].pick_at(next);
                    menu::change(s, o, to);
                }
            },
            None => {}
        }
    } else if act & BACK != 0 {
        menu::close(s);
    }
}

/// A row's control at the right of the list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    /// Off or on, as a switch.
    Switch(bool),
    /// One of a list: the value, its place ("2 / 5") and both arrows.
    Choice,
    /// A numeric choice as a slider: the knob's place on the track, 0 to 1.
    Slider { fraction: f32 },
}

/// The slider track and value, in the 1920 x 1080 reference: the track from
/// [`SLIDER_X0`] to [`SLIDER_X1`], the value right-aligned at [`SLIDER_VALUE_RIGHT`].
const SLIDER_X0: f32 = 560.0;
const SLIDER_X1: f32 = 735.0;
const SLIDER_VALUE_RIGHT: f32 = 958.0;

/// Picture options whose choices are a scale a slider shows, whatever their count.
const SLIDER_OPTIONS: [&str; 12] = [
    "upscaler_sharpening",
    "hud_scale",
    "exposure",
    "hdr_paper_white",
    "hdr_peak_nits",
    "gamma",
    "fov_third_on_foot",
    "fov_third_vehicle",
    "fov_first_on_foot",
    "fov_first_vehicle",
    "motion_blur_limit",
    "motion_blur_scale",
];

/// Whether an option's choices are a number line a slider shows: a listed
/// slider, or an untested numeric field with at least five strictly rising,
/// plainly numeric choices (no "default" stop).
fn slider_opt(opt: &super::Opt) -> bool {
    if SLIDER_OPTIONS.contains(&opt.def.key) {
        return opt.def.choices.len() >= 2;
    }
    let numeric = |c: &larp_game::settings::Choice| c.text != "default" && c.text.trim_end_matches('%').parse::<f64>().is_ok();
    opt.def.page == Page::Untested
        && opt.def.choices.len() >= 5
        && opt.def.choices.iter().all(numeric)
        && opt.def.choices.windows(2).all(|w| w[1].value > w[0].value)
}

/// Where the default of a layer option sits among its choices: the choice
/// nearest the layer's own default; for a title field, the title's own
/// value once read; the middle of the list when neither is known.
fn nearest_default_choice(opt: &super::Opt) -> usize {
    let layer = match opt.def.key {
        "upscaler_sharpening" => Some(0.0),
        "hud_scale" => Some(1.0),
        "exposure" => Some(0.0),
        "hdr_paper_white" => Some(150.0),
        "hdr_peak_nits" => Some(1000.0),
        "gamma" => Some(15.0),
        _ => None,
    };
    let want = layer.or(opt.title);
    let choices = opt.def.choices;
    match want {
        Some(v) => choices
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (a.value - v).abs().total_cmp(&(b.value - v).abs()))
            .map_or(0, |(i, _)| i),
        None => choices.len() / 2,
    }
}

/// The knob's place (0 to 1) on a slider option's value range.
fn opt_fraction(opt: &super::Opt) -> f32 {
    let choices = opt.def.choices;
    let (Some(first), Some(last)) = (choices.first(), choices.last()) else {
        return 0.0;
    };
    let span = last.value - first.value;
    if span.abs() < f64::EPSILON {
        return 0.0;
    }
    let index = opt.wanted.or_else(|| opt.default_choice()).unwrap_or_else(|| nearest_default_choice(opt)).min(choices.len() - 1);
    (((choices[index].value - first.value) / span) as f32).clamp(0.0, 1.0)
}

/// The choice of a slider option nearest its `fraction` (0 to 1).
fn opt_choice_at(opt: &super::Opt, fraction: f32) -> usize {
    let choices = opt.def.choices;
    let (Some(first), Some(last)) = (choices.first(), choices.last()) else {
        return 0;
    };
    let want = first.value + (last.value - first.value) * f64::from(fraction.clamp(0.0, 1.0));
    choices
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (a.value - want).abs().total_cmp(&(b.value - want).abs()))
        .map_or(0, |(i, _)| i)
}

/// Host start options shown as sliders: their values are numbers along a scale.
const SLIDER_STARTS: [&str; 4] = ["sensitivity", "haptics_gain", "panel_scale", "panel_opacity"];

fn slider_start(key: &str) -> bool {
    SLIDER_STARTS.contains(&key)
}

/// A start option's value indices, smallest number first.
fn start_order(o: &super::extra::Start) -> Vec<usize> {
    let mut order: Vec<usize> = (0..o.values.len()).collect();
    let number = |i: usize| o.values[i].0.parse::<f64>().unwrap_or(f64::INFINITY);
    order.sort_by(|&a, &b| number(a).total_cmp(&number(b)));
    order
}

/// A start option's place (0 to 1) on its slider for the value index `raw`.
fn start_fraction(order: &[usize], raw: usize) -> f32 {
    match order.iter().position(|&i| i == raw) {
        Some(at) if order.len() > 1 => at as f32 / (order.len() - 1) as f32,
        _ => 0.0,
    }
}

/// A start option's value index nearest `fraction` on its slider.
fn start_at(order: &[usize], fraction: f32) -> usize {
    let at = (fraction.clamp(0.0, 1.0) * (order.len().saturating_sub(1)) as f32).round() as usize;
    order.get(at).copied().unwrap_or(0)
}

/// Whether a row is shown as a slider.
fn item_is_slider(s: &State, item: Item) -> bool {
    match item {
        Item::Opt(o) => s.opts[o].env.is_none() && slider_opt(&s.opts[o]),
        Item::Start(i) => !super::extra::fixed(i) && slider_start(&super::extra::STARTS[i].key),
        Item::See => true,
        _ => false,
    }
}

/// Sets a slider row to the value nearest `fraction` (0 to 1) along its
/// track. True when the value changed.
fn set_slider(s: &mut State, item: Item, fraction: f32) -> bool {
    match item {
        Item::Opt(o) => {
            if s.opts[o].env.is_some() || !slider_opt(&s.opts[o]) {
                return false;
            }
            let choice = opt_choice_at(&s.opts[o], fraction);
            let to = s.opts[o].choice_pick(choice);
            if s.opts[o].wanted != to {
                menu::change(s, o, to);
                true
            } else {
                false
            }
        }
        Item::Start(i) => {
            if super::extra::fixed(i) || !slider_start(&super::extra::STARTS[i].key) {
                return false;
            }
            let order = start_order(&super::extra::STARTS[i]);
            let to = start_at(&order, fraction);
            if super::extra::current(s, i) != to {
                super::extra::set(s, i, to);
                true
            } else {
                false
            }
        }
        Item::See => {
            let n = menu::SEES.len();
            let at = (fraction.clamp(0.0, 1.0) * (n.saturating_sub(1)) as f32).round() as usize;
            let Some(&to) = menu::SEES.get(at.min(n.saturating_sub(1))) else {
                return false;
            };
            if menu::see(s) != to {
                menu::set_see(s, to);
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

/// A line of the list as it is laid out.
#[derive(Clone)]
enum Line {
    Heading(String),
    Row { label: String, value: String, values: Vec<String>, control: Control, dim: bool, pending: bool },
}

const LIST_TOP: f32 = 171.0;
const LIST_BOTTOM: f32 = 850.0;

#[derive(Clone)]
struct ListLayout {
    bounds: Vec<(f32, f32)>,
    scroll: f32,
}

impl ListLayout {
    fn new(lines: &[Line], picked: usize, previous: f32) -> Self {
        let mut y = LIST_TOP;
        let mut bounds = Vec::with_capacity(lines.len());
        for (i, line) in lines.iter().enumerate() {
            if i > 0 && matches!(line, Line::Heading(_)) {
                y += 30.0;
            }
            bounds.push((y, y + 68.0));
            y += 68.0;
        }
        let mut scroll = previous.clamp(0.0, (y - LIST_BOTTOM).max(0.0));
        if let Some(&(start, end)) = bounds.get(picked) {
            // Keep a section heading with its first row when scrolling back up.
            let start = if picked > 0 && matches!(lines[picked - 1], Line::Heading(_)) {
                bounds[picked - 1].0
            } else {
                start
            };
            scroll = scroll.clamp(end - LIST_BOTTOM, start - LIST_TOP);
        }
        Self { bounds, scroll }
    }
}

/// What the picture shows, read from the state under its lock, so that the
/// painting (at the present) needs nothing of it.
#[derive(Clone)]
struct View {
    chinese: bool,
    title: String,
    tabs: Vec<String>,
    tab: usize,
    lines: Vec<Line>,
    /// The row each line of the list belongs to (`None` for a heading).
    items: Vec<Option<Item>>,
    /// What the mouse pointer is over, for its highlight.
    hover: Option<Hover>,
    layout: ListLayout,
    picked: usize,
    help_title: String,
    help_text: String,
    options: Vec<(String, bool)>,
    /// The option the cursor is on while a value is chosen from the list.
    pub(super) choosing: Option<usize>,
    notes: Vec<String>,
    foot_note: Option<String>,
    pad: bool,
    ask_reset: bool,
    see: u8,
    /// The text's own scale (letters and button prompts, not the layout).
    text: f32,
    words: Words,
}

/// The look's own words in the language shown.
#[derive(Clone)]
struct Words {
    options: String,
    buttons: [(String, char); 5],
    reset_title: String,
    reset_text: String,
    yes: String,
    no: String,
}

fn upper(text: &str, chinese: bool) -> String {
    if chinese { text.to_owned() } else { text.to_uppercase() }
}

/// The sizes of the new look's text: kept value, message key, scale (as Darner's).
const TEXTS: [(&str, &str, f32); 4] =
    [("small", "look.text.small", 1.0), ("medium", "look.text.medium", 1.12), ("large", "look.text.large", 1.25), ("xlarge", "look.text.xlarge", 1.4)];

fn text_size(s: &State) -> (&'static str, &'static str, f32) {
    let kept = menu::value(s, "text");
    TEXTS.iter().copied().find(|t| Some(t.0) == kept.as_deref()).unwrap_or(TEXTS[0])
}

/// The text size kept in the menu's file, by its name (`small` when none).
pub(super) fn text_name(s: &State) -> &'static str {
    text_size(s).0
}

/// The names of the text sizes, the default first.
pub(super) fn text_names() -> Vec<&'static str> {
    TEXTS.iter().map(|t| t.0).collect()
}

fn heap_name(mb: Option<u32>) -> String {
    match mb {
        Some(mb) => format!("{mb} MiB"),
        None => format!("512 MiB ({})", t("look.heap.driver_default")),
    }
}

fn console_name(series_s: bool) -> &'static str {
    if series_s { "Xbox Series S" } else { "Xbox Series X" }
}

fn view(s: &mut State) -> View {
    let chinese = larp_core::i18n::language().starts_with("zh");
    let tabs = tabs(s);
    let tab = s.menu.look.tab.min(tabs.len() - 1);
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row.get(tab).copied().unwrap_or(0).min(list.len().saturating_sub(1));
    let style_words = [t("look.menu_style.new").to_owned(), t("look.menu_style.classic").to_owned()];
    let console_words = [console_name(false).to_owned(), console_name(true).to_owned()];
    let mut lines = Vec::new();
    let mut items: Vec<Option<Item>> = Vec::new();
    let mut picked = 0;
    let mut n = 0;
    let mut pending_any = false;
    for section in &tabs[tab].sections {
        if !section.title.is_empty() {
            lines.push(Line::Heading(upper(t(section.title), chinese)));
            items.push(None);
        }
        for item in &section.items {
            if n == at {
                picked = lines.len();
            }
            n += 1;
            items.push(Some(*item));
            lines.push(match *item {
                Item::Style => Line::Row {
                    label: t("look.menu_style.label").to_owned(),
                    value: style_words[usize::from(menu::classic(s))].clone(),
                    values: style_words.to_vec(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Export => Line::Row {
                    label: t("look.share.export.label").to_owned(),
                    value: t("look.share.export.value").to_owned(),
                    values: vec![t("look.share.export.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Import => Line::Row {
                    label: t("look.share.import.label").to_owned(),
                    value: t("look.share.import.value").to_owned(),
                    values: vec![t("look.share.import.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Recommend => Line::Row {
                    label: t("recommend.row.label").to_owned(),
                    value: t("recommend.row.value").to_owned(),
                    values: vec![t("recommend.row.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Restart => Line::Row {
                    label: t("look.restart.label").to_owned(),
                    value: t("look.restart.value").to_owned(),
                    values: vec![t("look.restart.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Exit => Line::Row {
                    label: t("look.exit.label").to_owned(),
                    value: t("look.exit.value").to_owned(),
                    values: vec![t("look.exit.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Bench => {
                    let value = if let Some((elapsed, total)) = larp_gpu::overlay::perf::benchmark_running() {
                        format!("{elapsed:.1} / {total:.1} s")
                    } else if let Some((_, r)) = larp_gpu::overlay::perf::benchmark_last() {
                        format!(
                            "{:.1} fps  ·  1% {:.1}  ·  0.1% {:.1}",
                            r.fps_mean,
                            fps_of_ms(r.ms_1pct_low),
                            fps_of_ms(r.ms_0p1pct_low)
                        )
                    } else {
                        t("look.bench.ready").to_owned()
                    };
                    Line::Row {
                        label: t("look.bench.label").to_owned(),
                        value: value.clone(),
                        values: vec![value],
                        control: Control::Choice,
                        dim: false,
                        pending: false,
                    }
                }
                Item::Diag => Line::Row {
                    label: t("look.diag.label").to_owned(),
                    value: t("look.diag.value").to_owned(),
                    values: vec![t("look.diag.value").to_owned()],
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Lab => {
                    let on = lab::enabled(s);
                    Line::Row {
                        label: t("look.lab.switch.label").to_owned(),
                        value: t(if on { "menu.choice.on" } else { "menu.choice.off" }).to_owned(),
                        values: vec![t("menu.choice.off").to_owned(), t("menu.choice.on").to_owned()],
                        control: Control::Switch(on),
                        dim: false,
                        pending: false,
                    }
                }
                Item::Profile(i) => {
                    let active = lab::active(s, i);
                    let value = t(if active { "look.profile.active" } else { "look.profile.apply" }).to_owned();
                    Line::Row {
                        label: lab::label(i),
                        value: value.clone(),
                        values: vec![value],
                        control: Control::Choice,
                        dim: false,
                        pending: false,
                    }
                }
                Item::ProfileRestore => {
                    let value = t("look.profile.restore.value").to_owned();
                    Line::Row {
                        label: t("look.profile.restore.label").to_owned(),
                        value: value.clone(),
                        values: vec![value],
                        control: Control::Choice,
                        dim: !lab::backup_available(s),
                        pending: false,
                    }
                }
                Item::KeyboardDriving => {
                    let on = mouse::keyboard_driving_wanted();
                    // (Never pending a restart: it applies at once, or this build does not have it.)
                    Line::Row {
                        label: t("controls.keyboard_driving.label").to_owned(),
                        value: t(if on { "menu.choice.on" } else { "menu.choice.off" }).to_owned(),
                        values: vec![t("menu.choice.off").to_owned(), t("menu.choice.on").to_owned()],
                        control: Control::Switch(on),
                        dim: false,
                        pending: false,
                    }
                }
                Item::Text => Line::Row {
                    label: t("look.text.label").to_owned(),
                    value: t(text_size(s).1).to_owned(),
                    values: TEXTS.iter().map(|x| t(x.1).to_owned()).collect(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Heap => {
                    let read = super::extra::heap();
                    let pending = super::extra::asked().is_some_and(|a| Some(Some(a)) != read);
                    pending_any |= pending;
                    let shown = super::extra::asked().map(Some).or(read);
                    Line::Row {
                        label: t("look.heap.label").to_owned(),
                        value: shown.map_or_else(|| t("look.heap.unknown").to_owned(), heap_name),
                        values: super::extra::HEAPS.iter().map(|&mb| heap_name(Some(mb))).collect(),
                        control: Control::Choice,
                        dim: read.is_none(),
                        pending,
                    }
                }
                Item::Start(i) => {
                    let o = &super::extra::STARTS[i];
                    let at = super::extra::current(s, i);
                    let fixed = super::extra::fixed(i);
                    let values: Vec<String> = o.values.iter().map(|v| super::extra::name(v.1).to_owned()).collect();
                    let off_on = o.values.len() == 2 && o.values.iter().all(|v| v.1.starts_with("menu.choice.o"));
                    let control = if off_on {
                        Control::Switch(o.values[at].0 == "1")
                    } else if !fixed && slider_start(o.key) {
                        Control::Slider { fraction: start_fraction(&start_order(o), at) }
                    } else {
                        Control::Choice
                    };
                    Line::Row {
                        label: t(&format!("look.start.{}.label", o.key)).to_owned(),
                        value: values[at].clone(),
                        control,
                        values,
                        dim: fixed,
                        pending: false,
                    }
                }
                Item::See => {
                    let now = menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(2);
                    Line::Row {
                        label: t("look.see.label").to_owned(),
                        value: format!("{} %", menu::see(s)),
                        values: menu::SEES.iter().map(|v| format!("{v} %")).collect(),
                        control: Control::Slider { fraction: now as f32 / (menu::SEES.len() - 1) as f32 },
                        dim: false,
                        pending: false,
                    }
                }
                Item::Console => {
                    let chosen = menu::series_s(s);
                    let running = crate::console::current() == crate::console::Console::SeriesS;
                    let pending = !menu::console_fixed() && chosen != running;
                    pending_any |= pending;
                    Line::Row {
                        label: t("look.console.label").to_owned(),
                        value: console_words[usize::from(chosen)].clone(),
                        values: console_words.to_vec(),
                        control: Control::Choice,
                        dim: menu::console_fixed(),
                        pending,
                    }
                }
                Item::Opt(o) => {
                    let opt = &s.opts[o];
                    let label = menu::setting_label(opt.def).to_owned();
                    match &opt.env {
                        Some((text, _)) => Line::Row {
                            label,
                            value: text.clone(),
                            values: vec![text.clone()],
                            control: Control::Choice,
                            dim: true,
                            pending: false,
                        },
                        None => {
                            let texts: Vec<&str> = opt.def.choices.iter().map(|c| c.text).collect();
                            let sized = |i: usize| with_size(s, opt, Some(i), opt.display_text(Some(i)));
                            let (values, control, value) = match opt.default_choice() {
                                Some(d) => {
                                    // The default is one of the choices: list the choices
                                    // alone, the default one marked, and show its control
                                    // (a switch or a slider) whatever the file holds.
                                    let cur = opt.wanted.unwrap_or(d);
                                    let control = if texts == ["off", "on"] {
                                        Control::Switch(cur == 1)
                                    } else if slider_opt(opt) {
                                        Control::Slider { fraction: opt_fraction(opt) }
                                    } else {
                                        Control::Choice
                                    };
                                    let values: Vec<String> = (0..opt.def.choices.len()).map(&sized).collect();
                                    let value = values[cur].clone();
                                    (values, control, value)
                                }
                                None => {
                                    let values: Vec<String> = std::iter::once(opt.display_text(None))
                                        .chain((0..opt.def.choices.len()).map(|i| opt.display_text(Some(i))))
                                        .collect();
                                    let control = match opt.wanted {
                                        Some(i) if texts == ["off", "on"] => Control::Switch(i == 1),
                                        _ if slider_opt(opt) => Control::Slider { fraction: opt_fraction(opt) },
                                        _ => Control::Choice,
                                    };
                                    let values: Vec<String> = values
                                        .into_iter()
                                        .enumerate()
                                        .map(|(j, v)| with_size(s, opt, j.checked_sub(1), v))
                                        .collect();
                                    let value = with_size(s, opt, opt.wanted, opt.display_text(opt.wanted));
                                    (values, control, value)
                                }
                            };
                            let pending = opt.wanted != opt.running && matches!(opt.when(s.live), When::Start(_));
                            pending_any |= pending;
                            Line::Row { label, value, values, control, dim: unused(s, opt), pending }
                        }
                    }
                }
            });
        }
    }
    let (help_title, help_text, options, mut notes) = match list.get(at) {
        Some(Item::Style) => (
            t("look.menu_style.label").to_owned(),
            t("look.menu_style.about").to_owned(),
            vec![(style_words[0].clone(), !menu::classic(s)), (style_words[1].clone(), menu::classic(s))],
            Vec::new(),
        ),
        Some(Item::Export) => (
            t("look.share.export.label").to_owned(),
            larp_core::i18n::format("look.share.export.about", &[&super::share::FILE_NAME]),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Import) => (
            t("look.share.import.label").to_owned(),
            t("look.share.import.about").to_owned(),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Recommend) => (
            t("recommend.row.label").to_owned(),
            t("recommend.row.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::Restart) => (
            t("look.restart.label").to_owned(),
            t("look.restart.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::Exit) => (
            t("look.exit.label").to_owned(),
            t("look.exit.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::Bench) => {
            let mut notes = Vec::new();
            if let Some((elapsed, total)) = larp_gpu::overlay::perf::benchmark_running() {
                notes.push(format!("{} {elapsed:.1} / {total:.1} s", t("look.bench.progress")));
            } else if let Some((_, r)) = larp_gpu::overlay::perf::benchmark_last() {
                notes.push(format!("{:.2} fps  ·  {:.2} ms mean  ·  {:.2} ms median", r.fps_mean, r.ms_mean, r.ms_median));
                if let (Some(a), Some(b)) = (r.ms_1pct_low, r.ms_0p1pct_low) {
                    notes.push(format!(
                        "1% low {:.1} fps ({:.2} ms)  ·  0.1% low {:.1} fps ({:.2} ms)",
                        1000.0 / a,
                        a,
                        1000.0 / b,
                        b
                    ));
                }
                notes.push(format!("longest {:.2} ms  ·  {} frames / {:.1} s", r.ms_max, r.frames, r.seconds));
                notes.push(t("look.bench.saved_hint").to_owned());
            } else {
                notes.push(t("look.bench.none").to_owned());
            }
            (t("look.bench.label").to_owned(), t("look.bench.about").to_owned(), Vec::new(), notes)
        }
        Some(Item::Diag) => (
            t("look.diag.label").to_owned(),
            t("look.diag.about").to_owned(),
            Vec::new(),
            vec![t("look.diag.effect").to_owned()],
        ),
        Some(Item::Lab) => {
            let on = lab::enabled(s);
            (
                t("look.lab.switch.label").to_owned(),
                t("look.lab.switch.about").to_owned(),
                vec![
                    (t("menu.choice.off").to_owned(), !on),
                    (t("menu.choice.on").to_owned(), on),
                ],
                Vec::new(),
            )
        }
        Some(&Item::Profile(i)) => (
            lab::label(i),
            lab::about(i),
            Vec::new(),
            vec![
                larp_core::i18n::format("look.profile.changes", &[&lab::targets(i).len()]),
                t("look.profile.about").to_owned(),
            ],
        ),
        Some(&Item::ProfileRestore) => (
            t("look.profile.restore.label").to_owned(),
            t("look.profile.restore.about").to_owned(),
            Vec::new(),
            if lab::backup_available(s) {
                vec![t("look.profile.restore.ready").to_owned()]
            } else {
                Vec::new()
            },
        ),
        Some(Item::KeyboardDriving) => (
            t("controls.keyboard_driving.label").to_owned(),
            t("controls.about.keyboard_driving").to_owned(),
            vec![
                (t("menu.choice.off").to_owned(), !mouse::keyboard_driving_wanted()),
                (t("menu.choice.on").to_owned(), mouse::keyboard_driving_wanted()),
            ],
            Vec::new(),
        ),
        Some(Item::Text) => (
            t("look.text.label").to_owned(),
            t("look.text.about").to_owned(),
            TEXTS.iter().map(|x| (t(x.1).to_owned(), x.0 == text_size(s).0)).collect(),
            Vec::new(),
        ),
        Some(Item::Heap) => {
            let read = super::extra::heap();
            let mut notes = vec![t("look.heap.admin").to_owned()];
            if read.is_none() {
                notes.push(t("look.heap.unknown").to_owned());
            }
            if let Some(a) = super::extra::asked() {
                notes.push(format!("\t{}", larp_core::i18n::format("look.heap.asked", &[&heap_name(Some(a))])));
            }
            (
                t("look.heap.label").to_owned(),
                t("look.heap.about").to_owned(),
                super::extra::HEAPS.iter().map(|&mb| (heap_name(Some(mb)), read == Some(Some(mb)))).collect(),
                notes,
            )
        }
        Some(&Item::Start(i)) => {
            let o = &super::extra::STARTS[i];
            let at = super::extra::current(s, i);
            let mut notes = if matches!(
                o.key,
                "display_mode"
                    | "graphics_preset"
                    | "ds_trigger_strength"
                    | "ds_lightbar"
                    | "haptics_gain"
                    | "sensitivity"
                    | "invert_y"
                    | "wheel_invert"
            ) || o.key.starts_with("panel_")
                || (o.key == "ds_haptics" && crate::modules::gameinput::dualsense_haptics_live())
                || (o.key == "vehicle_auto_center" && crate::vehicle::auto_center_hook_active())
            {
                Vec::new()
            } else {
                vec![t("look.console.next").to_owned()]
            };
            if super::extra::fixed(i) {
                notes.push(larp_core::i18n::format("look.start.fixed_by", &[&o.first.unwrap_or("")]));
            }
            (
                t(&format!("look.start.{}.label", o.key)).to_owned(),
                t(&format!("look.start.{}.about", o.key)).to_owned(),
                if slider_start(o.key) {
                    Vec::new()
                } else {
                    o.values.iter().enumerate().map(|(j, v)| (super::extra::name(v.1).to_owned(), j == at)).collect()
                },
                notes,
            )
        }
        Some(Item::See) => (
            t("look.see.label").to_owned(),
            t("look.see.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::Console) => {
            let chosen = menu::series_s(s);
            let running = crate::console::current() == crate::console::Console::SeriesS;
            let mut notes = vec![t("look.console.next").to_owned()];
            if menu::console_fixed() {
                notes.push(t("look.console.cli").to_owned());
            }
            notes.push(format!("\t{}", larp_core::i18n::format("menu.status.this_run", &[&console_name(running)])));
            (
                t("look.console.label").to_owned(),
                t("look.console.about").to_owned(),
                vec![(console_words[0].clone(), !chosen), (console_words[1].clone(), chosen)],
                notes,
            )
        }
        Some(&Item::Opt(o)) => {
            let opt = &s.opts[o];
            let resolved = opt.default_choice();
            let options = if slider_opt(opt) {
                Vec::new()
            } else if let Some(d) = resolved {
                // The choices alone; the one carrying the default is marked.
                let cur = opt.wanted.unwrap_or(d);
                (0..opt.def.choices.len())
                    .map(|i| (with_size(s, opt, Some(i), opt.display_text(Some(i))), i == cur))
                    .collect()
            } else {
                // The default named for whose it is: the game's or the layer's.
                let layer = opt.def.target.layer_default().is_some();
                let short = larp_core::i18n::text(if layer { "menu.value.default" } else { "menu.value.title" });
                let shown = opt.display_text(None);
                let whose = t(if layer { "look.default.layer_name" } else { "look.default.title_name" });
                // "Default (Nacho Cheese): DLSS ...", the value known after a colon.
                let detail = shown.strip_prefix(short).map(str::trim).and_then(|d| d.strip_prefix('(')).and_then(|d| d.strip_suffix(')'));
                let default_text = match detail {
                    Some(d) if !d.is_empty() => format!("{whose}: {d}"),
                    _ => whose.to_owned(),
                };
                let mut options = vec![(with_size(s, opt, None, default_text), opt.wanted.is_none())];
                options.extend((0..opt.def.choices.len()).map(|i| (with_size(s, opt, Some(i), opt.display_text(Some(i))), opt.wanted == Some(i))));
                options
            };
            let mut notes = Vec::new();
            // A setting the title takes by a frame reset while it runs: say so,
            // and that in this build the reset has crashed the game.
            if opt.env.is_none() && matches!(opt.when(s.live), When::Reset) {
                let key = if opt.def.key == "sync_interval" {
                    "setting.sync_interval.warning"
                } else {
                    "menu.warning.frame_reset"
                };
                notes.push(t(key).to_owned());
            }
            if matches!(opt.def.key, "scaling_mode" | "upscaler_mode") {
                let (w, h) = output_size(s);
                notes.push(larp_core::i18n::format("look.res.output", &[&format!("{w} × {h}")]));
                if unused(s, opt) {
                    notes.push(t(if opt.def.key == "scaling_mode" { "look.res.unused_upscaler" } else { "look.res.needs_upscaler" }).to_owned());
                }
            }
            match (&opt.env, opt.def.env) {
                (Some((text, _)), Some(var)) => notes.push(larp_core::i18n::format("menu.effect.env", &[&var, text])),
                _ => {
                    let when = opt.when(s.live);
                    let soon = matches!(when, When::Now | When::Reset);
                    let running = if opt.wanted != opt.running && !soon {
                        larp_core::i18n::format("menu.status.this_run", &[&opt.display_text(opt.running)])
                    } else {
                        super::ours_status(opt.def.target)
                    };
                    // A line after a tab: plain help under the pink note, in white.
                    notes.push(format!("{}\t{running}", super::file::when_localized(when)));
                }
            }
            if opt.env.is_none() && resolved.is_none() {
                // What the first value, the default, is.
                let key = if opt.def.target.layer_default().is_some() { "look.default.layer" } else { "look.default.title" };
                notes.push(format!("	{}", t(key)));
            }
            if s.manager.is_none() && opt.def.target.in_block() {
                notes.push(t("menu.status.no_hooks").to_owned());
            }
            (menu::setting_label(opt.def).to_owned(), menu::setting_about(opt.def).to_owned(), options, notes)
        }
        None => (String::new(), String::new(), Vec::new(), Vec::new()),
    };
    if tabs[tab].name == "look.tab.advanced" {
        notes.push(format!("\t{}", t("menu.page_about.untested")));
    }
    let foot_note = match &s.menu.note {
        Some(note) => Some(note.clone()),
        None if pending_any => Some(t("look.pending_restart").to_owned()),
        None => None,
    };
    s.menu.look.scroll.resize(tabs.len(), 0.0);
    let layout = ListLayout::new(&lines, picked, s.menu.look.scroll[tab]);
    s.menu.look.scroll[tab] = layout.scroll;
    View {
        chinese,
        title: t("look.title").to_owned(),
        tabs: tabs.iter().map(|t_| upper(t(t_.name), chinese)).collect(),
        tab,
        lines,
        items,
        hover: s.menu.look.hover,
        layout,
        picked,
        help_title: upper(&help_title, chinese),
        help_text,
        options,
        choosing: s.menu.look.choosing,
        notes,
        foot_note,
        pad: s.menu.look.pad,
        ask_reset: s.menu.look.ask_reset,
        see: menu::see(s),
        text: text_size(s).2,
        words: Words {
            options: t("look.options").to_owned(),
            buttons: [
                (upper(t("look.foot.reset_all"), chinese), 'Y'),
                (upper(t("look.foot.reset_default"), chinese), 'X'),
                (upper(t("look.foot.switch_tab"), chinese), 'T'),
                (upper(t("look.foot.select"), chinese), 'A'),
                (upper(t("look.foot.back"), chinese), 'B'),
            ],
            reset_title: upper(t("look.reset.title"), chinese),
            reset_text: t("look.reset.text").to_owned(),
            yes: upper(t("look.reset.yes"), chinese),
            no: upper(t("look.reset.no"), chinese),
        },
    }
}

fn opt_of<'a>(s: &'a State, key: &str) -> Option<&'a super::Opt> {
    s.opts.iter().find(|o| o.def.key == key)
}

/// The value an option has in the file (the environment's first), if any.
fn value_of(opt: &super::Opt) -> Option<f64> {
    match &opt.env {
        Some((_, v)) => Some(*v),
        None => opt.wanted.map(|i| opt.def.choices[i].value),
    }
}

/// The output size chosen (at the next start), else the console's default.
fn output_size(s: &State) -> (u32, u32) {
    match opt_of(s, "resolution").and_then(value_of) {
        Some(v) => larp_game::settings::size_of(v),
        None if crate::console::current() == crate::console::Console::SeriesS => (1920, 1080),
        None => (3840, 2160),
    }
}

/// Whether DLSS or FSR upscales (the default is the layer's DLSS or FSR).
fn upscaler_on(s: &State) -> bool {
    opt_of(s, "upscaler").and_then(value_of).is_none_or(|v| v != 0.0)
}

/// Whether the option does nothing as the others stand.
fn unused(s: &State, opt: &super::Opt) -> bool {
    match opt.def.key {
        "scaling_mode" => upscaler_on(s),
        "upscaler_mode" => !upscaler_on(s),
        _ => false,
    }
}

/// The render size of a value of the render scale or of the upscaler's mode,
/// after its name: "2/3 · 1280 × 720".
fn with_size(s: &State, opt: &super::Opt, pick: Option<usize>, text: String) -> String {
    let (w, h) = output_size(s);
    let size = match opt.def.key {
        "scaling_mode" => {
            let i = match pick {
                Some(i) => Some(i),
                None => opt.title.map(|v| v as usize),
            };
            i.and_then(|i| opt.def.choices.get(i)).and_then(|c| {
                let (a, b) = c.text.split_once('/')?;
                let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
                Some(((w as f64 * a / b).round() as u32, (h as f64 * a / b).round() as u32))
            })
        }
        "upscaler_mode" => {
            let r = match &opt.env {
                Some((_, v)) => *v,
                None => pick.map_or(0.5, |i| opt.def.choices[i].value),
            };
            let side = |x: u32| (((x as f64 * r) / 16.0).round() as u32 * 16).max(16);
            Some((side(w), side(h)))
        }
        _ => None,
    };
    match size {
        Some((a, b)) => format!("{text} · {a} × {b}"),
        None => text,
    }
}

/// Frame rate from a frame time in ms (0 when none).
fn fps_of_ms(ms: Option<f32>) -> f32 {
    ms.filter(|m| *m > 0.0).map_or(0.0, |m| 1000.0 / m)
}

/// The package's `logs` folder: `settings.ini` lives in `<root>/data/<title>/`, so its
/// third parent is the package root. Falls back to `logs` beside the working directory.
fn logs_dir(s: &State) -> std::path::PathBuf {
    s.path
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .map(|root| root.join("logs"))
        .unwrap_or_else(|| std::path::PathBuf::from("logs"))
}

fn unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn env_lines() -> Vec<String> {
    let mut vars: Vec<(String, String)> = std::env::vars().filter(|(k, _)| k.starts_with("LARP_")).collect();
    vars.sort();
    vars.into_iter().map(|(k, v)| format!("{k}={v}")).collect()
}

fn bench_text(r: &larp_gpu::overlay::perf::BenchmarkResult) -> String {
    let mut text = String::new();
    text.push_str("Nacho Cheese benchmark\n");
    text.push_str(&format!("unix time: {}\n", unix_secs()));
    text.push_str(&format!("requested/measured seconds: {:.2}\n", r.seconds));
    text.push_str(&format!("frames: {}\n", r.frames));
    text.push_str(&format!("fps mean: {:.2}\n", r.fps_mean));
    text.push_str(&format!("ms mean: {:.3}\n", r.ms_mean));
    text.push_str(&format!("ms median: {:.3}\n", r.ms_median));
    if let (Some(one), Some(tenth)) = (r.ms_1pct_low, r.ms_0p1pct_low) {
        text.push_str(&format!("1% low: {:.2} fps ({:.3} ms)\n", 1000.0 / one, one));
        text.push_str(&format!("0.1% low: {:.2} fps ({:.3} ms)\n", 1000.0 / tenth, tenth));
    }
    text.push_str(&format!("longest frame: {:.3} ms\n", r.ms_max));
    text.push_str("\nLARP_* environment:\n");
    for line in env_lines() {
        text.push_str(&line);
        text.push('\n');
    }
    text
}

fn write_benchmark(s: &State, r: &larp_gpu::overlay::perf::BenchmarkResult) -> std::io::Result<std::path::PathBuf> {
    let dir = logs_dir(s);
    std::fs::create_dir_all(&dir)?;
    let text = bench_text(r);
    let path = dir.join(format!("benchmark-{}.txt", unix_secs()));
    std::fs::write(&path, &text)?;
    let _ = std::fs::write(dir.join("nacho-benchmark.txt"), &text);
    Ok(path)
}

fn write_diagnostics(s: &State) -> std::io::Result<std::path::PathBuf> {
    let dir = logs_dir(s);
    std::fs::create_dir_all(&dir)?;
    let mut text = String::from("Nacho Cheese diagnostics\n");
    text.push_str(&format!("unix time: {}\n", unix_secs()));
    if let Ok(exe) = std::env::current_exe() {
        text.push_str(&format!("executable: {}\n", exe.display()));
    }
    if let Ok(cwd) = std::env::current_dir() {
        text.push_str(&format!("working directory: {}\n", cwd.display()));
    }
    let [replaced, refused, untranslated] = larp_gpu::shader_replace::counts();
    text.push_str(&format!(
        "shader replacements since start: replaced {replaced}, refused {refused}, files for programs that do not translate {untranslated}\n"
    ));
    text.push_str("\nLARP_* environment:\n");
    for line in env_lines() {
        text.push_str(&line);
        text.push('\n');
    }
    text.push_str("\nlast benchmark:\n");
    match larp_gpu::overlay::perf::benchmark_last() {
        Some((_, r)) => text.push_str(&bench_text(&r)),
        None => text.push_str("none this run\n"),
    }
    text.push_str(&format!("\nsettings.ini ({}) - read verbatim as text:\n", s.path.display()));
    match std::fs::read(&s.path) {
        Ok(bytes) => text.push_str(&String::from_utf8_lossy(&bytes)),
        Err(e) => text.push_str(&format!("could not read: {e}\n")),
    }
    let path = dir.join("nacho-diagnostics.txt");
    std::fs::write(&path, &text)?;
    Ok(path)
}

/// If the menu is open when a benchmark finishes, save its report under `logs\` and note it.
fn poll_benchmark(s: &mut State) {
    let Some((id, r)) = larp_gpu::overlay::perf::benchmark_last() else {
        return;
    };
    if id <= s.menu.look.bench_seen {
        return;
    }
    s.menu.look.bench_seen = id;
    let summary = format!("{:.2} fps, 1% low {:.1} fps, 0.1% low {:.1} fps", r.fps_mean, fps_of_ms(r.ms_1pct_low), fps_of_ms(r.ms_0p1pct_low));
    s.menu.note = Some(match write_benchmark(s, &r) {
        Ok(path) => format!("{} {summary} · {}", t("look.bench.done"), path.display()),
        Err(e) => format!("{} {summary} ({e})", t("look.bench.done")),
    });
}

/// Shows the menu as it stands in the new look, from the next present on.
/// False if it cannot be (the caller shows the classic panel).
pub(super) fn show(s: &mut State) -> bool {
    if s.opts.is_empty() {
        return false;
    }
    poll_benchmark(s);
    let v = view(s);
    // A first painting here, small, tells whether GDI paints at all.
    if paint(&v, 320, 180).is_none() {
        return false;
    }
    larp_gpu::overlay::show_painted(Arc::new(move |w, h| paint(&v, w, h)));
    true
}

// ---------------------------------------------------------------- painting

type Rgb = (u8, u8, u8);

// Nacho Sol theme (the classic panel's and the launcher's): a charred-night
// ground, warm cream text, queso gold for the row picked and the accents,
// salsa red for warnings and jalapeño green for what is on.
const PLUM_TL: Rgb = (0x20, 0x18, 0x13);
const PLUM_BL: Rgb = (0x13, 0x0E, 0x0B);
const PLUM_TR: Rgb = (0x35, 0x26, 0x17);
const PLUM_BR: Rgb = (0x1C, 0x14, 0x10);
const WHITE: Rgb = (0xFF, 0xF3, 0xDC);
const IVORY: Rgb = (0xFF, 0xF3, 0xDC);
const LILAC: Rgb = (0xF6, 0xB5, 0x3C);
const GOLD: Rgb = (0xF6, 0xB5, 0x3C);
const NOW: Rgb = (0x7B, 0xDA, 0x85);
const INK: Rgb = (0x1B, 0x15, 0x12);
const PINK: Rgb = (0xFF, 0x7A, 0x6E);
const DIM: Rgb = (0xC7, 0xB6, 0x9A);

const TITLE_FACE: &str = "Bahnschrift SemiBold Condensed";
const HEAD_FACE: &str = "Bahnschrift SemiBold Condensed";
const BODY_FACE: &str = "Verdana";
const CHINESE_FACE: &str = "Microsoft YaHei UI";

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    clr_used: u32,
    clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[repr(C)]
struct GdiSize {
    cx: i32,
    cy: i32,
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    fn DeleteDC(hdc: *mut c_void) -> i32;
    fn CreateDIBSection(
        hdc: *mut c_void,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: *mut c_void,
        offset: u32,
    ) -> *mut c_void;
    fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
    fn DeleteObject(object: *mut c_void) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> *mut c_void;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn TextOutW(hdc: *mut c_void, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, count: i32, size: *mut GdiSize) -> i32;
    fn GdiFlush() -> i32;
}

const TRANSPARENT: i32 = 1;
const ANTIALIASED_QUALITY: u32 = 4;
const DEFAULT_CHARSET: u32 = 1;

type Font = (&'static str, u32, i32);

/// A DIB section to paint on: shapes into its pixels, text with GDI as it
/// comes (GDI leaves the alpha byte of the pixels it touched at 0, which
/// [`Canvas::finish`] makes solid).
struct Canvas {
    dc: *mut c_void,
    bitmap: *mut c_void,
    old: *mut c_void,
    bits: *mut u8,
    w: i32,
    h: i32,
    fonts: HashMap<Font, *mut c_void>,
    chinese: bool,
}

impl Canvas {
    fn new(w: u32, h: u32, chinese: bool) -> Option<Canvas> {
        let info = BitmapInfo {
            header: BitmapInfoHeader {
                size: size_of::<BitmapInfoHeader>() as u32,
                width: w as i32,
                height: -(h as i32),
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_pels_per_meter: 0,
                y_pels_per_meter: 0,
                clr_used: 0,
                clr_important: 0,
            },
            colors: [0],
        };
        // SAFETY: a DC and a DIB section of our own, released in `drop`.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT);
            Some(Canvas { dc, bitmap, old, bits: bits.cast(), w: w as i32, h: h as i32, fonts: HashMap::new(), chinese })
        }
    }

    fn px(&mut self) -> &mut [u8] {
        // SAFETY: the DIB section's pixels, 4 bytes each, ours while the canvas lives; GDI's
        // drawing so far is finished first.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize)
        }
    }

    fn font(&mut self, (face, px, weight): Font) -> *mut c_void {
        let face = if self.chinese { CHINESE_FACE } else { face };
        *self.fonts.entry((face, px, weight)).or_insert_with(|| {
            let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
            // SAFETY: a font of our own, deleted in `drop`.
            unsafe { CreateFontW(-(px as i32), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, name.as_ptr()) }
        })
    }

    fn width(&mut self, text: &str, font: Font) -> f32 {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = GdiSize { cx: 0, cy: 0 };
        // SAFETY: our DC and font; the text and size are ours.
        unsafe {
            SelectObject(self.dc, f);
            GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut size);
        }
        size.cx as f32
    }

    /// Text at `x` with its middle at `mid`.
    fn text(&mut self, x: f32, mid: f32, text: &str, font: Font, (r, g, b): Rgb) {
        let f = self.font(font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let top = mid - font.1 as f32 * if font.0 == BODY_FACE { 0.70 } else { 0.62 };
        // SAFETY: our DC and font; the text is ours.
        unsafe {
            SelectObject(self.dc, f);
            SetTextColor(self.dc, u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16);
            TextOutW(self.dc, x.round() as i32, top.round() as i32, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn text_right(&mut self, right: f32, mid: f32, text: &str, font: Font, rgb: Rgb) {
        let w = self.width(text, font);
        self.text(right - w, mid, text, font, rgb);
    }

    /// `text` cut with "…" to fit `room`.
    fn fitted(&mut self, text: &str, font: Font, room: f32) -> String {
        if self.width(text, font) <= room {
            return text.to_owned();
        }
        let chars: Vec<char> = text.chars().collect();
        for n in (0..chars.len()).rev() {
            let cut = chars[..n].iter().collect::<String>().trim_end().to_owned() + "…";
            if self.width(&cut, font) <= room {
                return cut;
            }
        }
        String::new()
    }

    /// `text` broken into lines no wider than `room`.
    fn wrap(&mut self, text: &str, font: Font, room: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        let cjk = text.chars().any(|c| larp_core::i18n::char_width(c) > 1);
        let pieces: Vec<String> =
            if cjk { text.chars().map(String::from).collect() } else { text.split_whitespace().map(|w| format!("{w} ")).collect() };
        for p in pieces {
            let next = format!("{line}{p}");
            if !line.is_empty() && self.width(next.trim_end(), font) > room {
                lines.push(line.trim_end().to_owned());
                line = p;
            } else {
                line = next;
            }
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_owned());
        }
        lines
    }

    /// `rgb` over pixel `(x, y)` by `a`; `solid`: the pixel becomes as solid as that much of it.
    fn put(px: &mut [u8], w: i32, h: i32, x: i32, y: i32, (r, g, b): Rgb, a: f32, solid: bool) {
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let a = a.min(1.0);
        let i = (y * w + x) as usize * 4;
        let p = &mut px[i..i + 4];
        p[0] = mix(p[0], b, a);
        p[1] = mix(p[1], g, a);
        p[2] = mix(p[2], r, a);
        if solid {
            let old = if p[3] == 0 { 255.0 } else { f32::from(p[3]) };
            p[3] = (old + (255.0 - old) * a).round().clamp(1.0, 255.0) as u8;
        }
    }

    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rgb: Rgb, a: f32, solid: bool) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
            let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
            for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
                let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, rgb, a * cx * cy, solid);
            }
        }
    }

    fn gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, left: Rgb, right: Rgb) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        let span = (x1 - x0).max(1.0);
        for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
            let t = ((x as f32 + 0.5 - x0) / span).clamp(0.0, 1.0);
            let cx = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).clamp(0.0, 1.0);
            let c = mix_rgb(left, right, t);
            for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
                let cy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).clamp(0.0, 1.0);
                Self::put(px, w, h, x, y, c, cx * cy, true);
            }
        }
    }

    fn outline(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, rgb: Rgb, a: f32) {
        self.rect(x0, y0, x1, y0 + t, rgb, a, true);
        self.rect(x0, y1 - t, x1, y1, rgb, a, true);
        self.rect(x0, y0 + t, x0 + t, y1 - t, rgb, a, true);
        self.rect(x1 - t, y0 + t, x1, y1 - t, rgb, a, true);
    }

    /// A shape by its signed distance (negative inside) over its box, smoothed at the edge.
    fn shape(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), rgb: Rgb, a: f32, solid: bool, d: impl Fn(f32, f32) -> f32) {
        let (w, h) = (self.w, self.h);
        let px = self.px();
        for y in (y0.floor() as i32 - 1).max(0)..(y1.ceil() as i32 + 1).min(h) {
            for x in (x0.floor() as i32 - 1).max(0)..(x1.ceil() as i32 + 1).min(w) {
                let cover = (0.5 - d(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    Self::put(px, w, h, x, y, rgb, a * cover, solid);
                }
            }
        }
    }

    fn capsule(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: Rgb) {
        let r = h / 2.0;
        let (ax, bx, cy) = (x + r, x + w - r, y + r);
        self.shape((x, y, x + w, y + h), rgb, 1.0, true, |px, py| {
            let qx = px.clamp(ax, bx);
            ((px - qx).powi(2) + (py - cy).powi(2)).sqrt() - r
        });
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, rgb: Rgb) {
        self.shape((cx - r, cy - r, cx + r, cy + r), rgb, 1.0, true, |px, py| ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r);
    }

    fn ring(&mut self, cx: f32, cy: f32, r: f32, t: f32, rgb: Rgb) {
        self.shape((cx - r - t, cy - r - t, cx + r + t, cy + r + t), rgb, 1.0, true, |px, py| {
            (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs() - t / 2.0
        });
    }

    fn line(&mut self, (ax, ay): (f32, f32), (bx, by): (f32, f32), t: f32, rgb: Rgb) {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let r = t / 2.0;
        let b = (ax.min(bx) - r, ay.min(by) - r, ax.max(bx) + r, ay.max(by) + r);
        self.shape(b, rgb, 1.0, true, |px, py| {
            let s = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
            ((px - ax - s * dx).powi(2) + (py - ay - s * dy).powi(2)).sqrt() - r
        });
    }

    /// A chevron pointing left or right, its middle at `(x, y)`, `h` high.
    fn chevron(&mut self, x: f32, y: f32, h: f32, right: bool, rgb: Rgb) {
        let w = h * 0.45 * if right { 1.0 } else { -1.0 };
        let t = (h * 0.13).max(1.4);
        self.line((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y), t, rgb);
        self.line((x + w / 2.0, y), (x - w / 2.0, y + h / 2.0), t, rgb);
    }

    /// The picture as RGBA: GDI's letters (alpha left at 0) made solid.
    fn finish(mut self) -> Vec<[u8; 4]> {
        self.px().chunks_exact(4).map(|p| [p[2], p[1], p[0], if p[3] == 0 { 255 } else { p[3] }]).collect()
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: objects created by `new` and `font`, deselected before deletion.
        unsafe {
            SelectObject(self.dc, self.old);
            for &f in self.fonts.values() {
                DeleteObject(f);
            }
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn mix(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round().clamp(0.0, 255.0) as u8
}

fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (mix(a.0, b.0, t), mix(a.1, b.1, t), mix(a.2, b.2, t))
}

/// The reference's measures scaled into the picture: `k` reference pixels to one, and the
/// 16:9 area's corner.
#[derive(Clone, Copy)]
struct Geo {
    k: f32,
    ox: f32,
    oy: f32,
    /// The text's own scale ([`TEXTS`]).
    text: f32,
}

impl Geo {
    fn x(&self, v: f32) -> f32 {
        self.ox + v * self.k
    }
    fn y(&self, v: f32) -> f32 {
        self.oy + v * self.k
    }
    fn s(&self, v: f32) -> f32 {
        v * self.k
    }
    fn px(&self, v: f32) -> u32 {
        (v * self.k * self.text).round().max(8.0) as u32
    }
}

/// A row's control at the right of the list, its middle at `mid`.
#[allow(clippy::too_many_arguments)]
fn draw_control(
    c: &mut Canvas,
    geo: Geo,
    control: Control,
    value: &str,
    values: &[String],
    mid: f32,
    arrow_right: f32,
    picked: bool,
    dim: bool,
    font: Font,
    label_end: f32,
    yes_no: (&str, &str),
) {
    let ink = if picked { INK } else if dim { DIM } else { WHITE };
    let chevron_h = geo.s(17.0);
    match control {
        Control::Switch(on) => {
            // The word, then the switch at the right.
            let (x, wd, ht) = (geo.x(875.0), geo.s(61.0), geo.s(28.0));
            let track = if on {
                NOW
            } else if picked {
                (0x8A, 0x7A, 0x66)
            } else {
                (0x5A, 0x4A, 0x3A)
            };
            c.capsule(x, mid - ht / 2.0, wd, ht, track);
            let r = ht / 2.0 - geo.s(3.0);
            let cx = if on { x + wd - ht / 2.0 } else { x + ht / 2.0 };
            c.disc(cx, mid, r, IVORY);
            c.text_right(geo.x(855.0), mid, if on { yes_no.0 } else { yes_no.1 }, font, ink);
        }
        Control::Choice => {
            // As Darner's: the value, its place in the list ("1 / 4"), then both arrows at the right.
            let left = geo.x(arrow_right - 36.0);
            let right = geo.x(arrow_right);
            let at = values.iter().position(|v| v == value);
            let mut end = geo.x(855.0);
            if let (Some(i), true) = (at, values.len() > 1) {
                let count = format!("{}  /  {}", i + 1, values.len());
                c.text_right(end, mid, &count, font, ink);
                end -= c.width(&count, font) + geo.s(26.0);
            }
            let room = (end - label_end - geo.s(40.0)).max(geo.s(200.0));
            let shown = c.fitted(value, font, room);
            c.text_right(end, mid, &shown, font, ink);
            if values.len() > 1 {
                c.chevron(left, mid, chevron_h, false, ink);
                c.chevron(right, mid, chevron_h, true, ink);
            }
        }
        Control::Slider { fraction } => {
            // A track, the part filled up to the knob, and the value at the right.
            let (x0, x1) = (geo.x(SLIDER_X0), geo.x(SLIDER_X1));
            let ht = geo.s(6.0);
            let f = fraction.clamp(0.0, 1.0);
            let base = if picked { (0x2E, 0x24, 0x1A) } else { WHITE };
            let a = if picked { 0.30 } else { 0.22 };
            let r = ht / 2.0;
            c.shape((x0 - r, mid - r, x1 + r, mid + r), base, a, false, |px, py| {
                let qx = px.clamp(x0 + r, x1 - r);
                ((px - qx).powi(2) + (py - mid).powi(2)).sqrt() - r
            });
            let kx = x0 + (x1 - x0) * f;
            let fill = if picked { INK } else if dim { DIM } else { GOLD };
            if kx - x0 >= ht {
                c.capsule(x0, mid - r, kx - x0, ht, fill);
            }
            let kr = geo.s(10.0);
            c.disc(kx, mid, kr, fill);
            if picked {
                c.ring(kx, mid, kr, geo.s(2.4), IVORY);
            }
            let room = geo.s(SLIDER_VALUE_RIGHT - SLIDER_X1 - 8.0);
            let shown = c.fitted(value, font, room);
            c.text_right(geo.x(SLIDER_VALUE_RIGHT), mid, &shown, font, ink);
        }
    }
}

/// A button's word and its key at the foot, ending at `right`. Where it begins.
#[allow(clippy::too_many_arguments)]
fn foot_button(c: &mut Canvas, geo: Geo, right: f32, mid: f32, word: &str, key: char, pad: bool, px: u32) -> f32 {
    let r = geo.s(17.0) * geo.text;
    let gap = geo.s(14.0) * geo.text;
    let key_font = (HEAD_FACE, geo.px(19.0), 400);
    let boxed = |c: &mut Canvas, k: &str| {
        let kw = c.width(k, key_font);
        let key_w = kw + geo.s(22.0);
        c.outline(right - key_w, mid - r, right, mid + r, geo.s(2.0).max(1.0), WHITE, 1.0);
        c.text(right - key_w + geo.s(11.0), mid, k, key_font, WHITE);
        key_w
    };
    let key_w = if key == 'T' {
        boxed(c, if pad { "LB / RB" } else { "Q / E" })
    } else if pad {
        let cx = right - r;
        c.ring(cx, mid, r - geo.s(1.0), geo.s(2.2), WHITE);
        let k = key.to_string();
        let kf = (HEAD_FACE, geo.px(22.0), 400);
        let kw = c.width(&k, kf);
        c.text(cx - kw / 2.0, mid, &k, kf, WHITE);
        2.0 * r
    } else {
        boxed(
            c,
            match key {
                'A' => "ENTER",
                'X' => "SPACE",
                'Y' => "F",
                _ => "ESC",
            },
        )
    };
    let font = (HEAD_FACE, px, 400);
    let ww = c.width(word, font);
    let x = right - key_w - gap - ww;
    c.text(x, mid, word, font, WHITE);
    x
}

/// Where the controls were drawn by the last paint, in the 1920 x 1080
/// reference, for the mouse: tabs, rows (with the zones of their controls)
/// and the options listed at the right.
#[derive(Clone, Default)]
struct Hits {
    output: (u32, u32),
    tab: usize,
    tabs: Vec<(f32, f32)>,
    rows: Vec<HitRow>,
    options: Vec<HitOption>,
    /// The row picked when it was painted (what the options listed belong to).
    picked: Option<Item>,
}

#[derive(Clone)]
struct HitRow {
    item: Item,
    /// Its place in the tab's rows (what `Place::row` holds).
    list: usize,
    y0: f32,
    y1: f32,
    /// The slider's track, widened for a forgiving grab.
    slider: Option<(f32, f32)>,
    switch: Option<(f32, f32)>,
    /// The arrows of a choice: `(split, right)`; the left arrow reaches
    /// `split - 36` and the right one `split + 36`.
    arrows: Option<(f32, f32)>,
}

#[derive(Clone)]
struct HitOption {
    /// Its place in the list at the right (the default first).
    index: usize,
    y0: f32,
    y1: f32,
}

static HITS: Mutex<Option<Hits>> = Mutex::new(None);

/// What the mouse pointer is over at `(x, y)` of the reference.
fn hover_at(hits: &Hits, x: f32, y: f32) -> Option<Hover> {
    if (70.0..=120.0).contains(&y)
        && let Some(i) = hits.tabs.iter().position(|&(x0, x1)| (x0..=x1).contains(&x))
    {
        return Some(Hover::Tab(i));
    }
    if (171.0..=850.0).contains(&y)
        && (33.0..=970.0).contains(&x)
        && let Some(row) = hits.rows.iter().find(|r| (r.y0..=r.y1).contains(&y))
    {
        let on_slider = row.slider.is_some_and(|(x0, x1)| (x0..=x1).contains(&x));
        return Some(if on_slider { Hover::Slider(row.item) } else { Hover::Row(row.item) });
    }
    if let Some(o) = hits.options.iter().find(|o| (1182.0..=1869.0).contains(&x) && (o.y0..=o.y1).contains(&y)) {
        return Some(Hover::Option(o.index));
    }
    None
}

/// A slider track's fraction (0 to 1) at `x` of the reference.
fn slider_fraction(x: f32, x0: f32, x1: f32) -> f32 {
    ((x - x0) / (x1 - x0).max(1e-3)).clamp(0.0, 1.0)
}

/// The mouse cursor in the game's client area: its place (0 to 1 across
/// and down) and whether the left button is down; none while another
/// window is in front.
#[cfg(windows)]
fn cursor() -> Option<(f32, f32, bool)> {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY: plain queries of the foreground window, the cursor and a key's state.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, &mut pid);
        if pid != std::process::id() {
            return None;
        }
        let mut point = POINT::default();
        if GetCursorPos(&mut point) == 0 {
            return None;
        }
        let mut rect = RECT::default();
        if GetClientRect(window, &mut rect) == 0 {
            return None;
        }
        let (cw, ch) = (rect.right - rect.left, rect.bottom - rect.top);
        if cw <= 0 || ch <= 0 {
            return None;
        }
        let mut origin = POINT::default();
        if ClientToScreen(window, &mut origin) == 0 {
            return None;
        }
        let nx = (point.x - origin.x) as f32 / cw as f32;
        let ny = (point.y - origin.y) as f32 / ch as f32;
        let down = (GetAsyncKeyState(i32::from(VK_LBUTTON)) as u16 & 0x8000) != 0;
        Some((nx, ny, down))
    }
}

#[cfg(not(windows))]
fn cursor() -> Option<(f32, f32, bool)> {
    None
}

/// Where the cursor at `(nx, ny)` of the window's client falls in the 1920
/// x 1080 reference: the painted picture is squeezed as the overlay
/// squeezes it ([`larp_gpu::overlay::painted_placement`]) and letterboxed
/// by `paint`.
fn reference_point(output: (u32, u32), nx: f32, ny: f32) -> Option<(f32, f32)> {
    let (w, h) = (output.0 as f32, output.1 as f32);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (fx, fy, at_x, at_y) = larp_gpu::overlay::painted_placement(output);
    let pic_x = (nx * w - at_x) / fx;
    let pic_y = (ny * h - at_y) / fy;
    let k = (w / 1920.0).min(h / 1080.0);
    let ox = (w - 1920.0 * k) / 2.0;
    let oy = (h - 1080.0 * k) / 2.0;
    Some(((pic_x - ox) / k, (pic_y - oy) / k))
}

/// Steps a chosen row forward (or back) one value, as the arrows do.
fn step_row(s: &mut State, item: Item, back: bool) -> bool {
    // The preset row's arrows apply the performance preset (forward) or put back what was there.
    if let Item::Start(i) = item
        && super::extra::STARTS[i].key == "graphics_preset"
    {
        if back {
            super::extra::restore_performance_preset(s);
        } else {
            super::extra::apply_performance_preset(s);
        }
        return true;
    }
    let Some((count, now)) = values_of(s, &item) else {
        return false;
    };
    if count < 2 {
        return false;
    }
    let to = if back { (now + count - 1) % count } else { (now + 1) % count };
    if to == now {
        return false;
    }
    set_to(s, item, to);
    true
}

/// What a left click at `(x, y)` of the reference does, from the layout the
/// last paint recorded `hits`: a tab, an option of the list at the right, or
/// a row (picked, and its control where the click is on it). True when the
/// picture should be made anew.
fn click_at(s: &mut State, hits: &Hits, x: f32, y: f32) -> bool {
    let mut changed = false;
    // A tab.
    if (70.0..=120.0).contains(&y)
        && let Some(i) = hits.tabs.iter().position(|&(x0, x1)| (x0..=x1).contains(&x))
    {
        if i != s.menu.look.tab {
            s.menu.look.tab = i;
            s.menu.look.choosing = None;
            s.menu.look.hover = None;
            return true;
        }
        return false;
    }
    // An option of the list at the right (for the row picked).
    if let Some(item) = hits.picked
        && let Some(opt) = hits.options.iter().find(|o| (1182.0..=1869.0).contains(&x) && (o.y0..=o.y1).contains(&y))
        && values_of(s, &item).is_some_and(|(count, _)| opt.index < count)
    {
        s.menu.look.choosing = None;
        set_to(s, item, opt.index);
        return true;
    }
    // A row of the tab: picked, and its control where the pointer is on it.
    if (171.0..=850.0).contains(&y)
        && (33.0..=970.0).contains(&x)
        && let Some(row) = hits.rows.iter().find(|r| (r.y0..=r.y1).contains(&y))
    {
        let tab = s.menu.look.tab;
        if let Some(slot) = s.menu.look.row.get_mut(tab)
            && *slot != row.list
        {
            *slot = row.list;
            // A value list opened on the row left goes with it.
            s.menu.look.choosing = None;
            changed = true;
        }
        // The Exit row is a button: a click on it ends the game at once.
        if row.item == Item::Exit {
            crate::modules::lifecycle::exit_game();
            return true;
        }
        // Lab rows with a single value are buttons: a click on the value at the
        // right runs the row (profiles, restore, benchmark, diagnostics).
        if matches!(row.item, Item::Profile(_) | Item::ProfileRestore | Item::Bench | Item::Diag) && x >= 600.0 {
            act_on(s, CONFIRM);
            return true;
        }
        if let Some((x0, x1)) = row.slider
            && (x0..=x1).contains(&x)
        {
            // On the track: the value there, and held for a drag.
            s.menu.look.drag = Some(Drag { item: row.item, x0, x1 });
            if set_slider(s, row.item, slider_fraction(x, x0, x1)) {
                changed = true;
            }
        } else if let Some((x0, x1)) = row.switch
            && (x0..=x1).contains(&x)
        {
            if step_row(s, row.item, false) {
                changed = true;
            }
        } else if let Some((split, _)) = row.arrows
            && ((split - 36.0)..=(split + 36.0)).contains(&x)
        {
            if step_row(s, row.item, x < split) {
                changed = true;
            }
        }
    }
    changed
}

/// The mouse's share of a poll while the new look is open: hover, clicks
/// (tabs, rows, the options at the right, switches, arrows) and slider
/// drags. True when the picture should be made anew.
pub(super) fn pointer(s: &mut State) -> bool {
    let Some((nx, ny, down)) = cursor() else {
        let reset = s.menu.look.button_down || s.menu.look.drag.is_some();
        s.menu.look.button_down = false;
        s.menu.look.drag = None;
        return reset;
    };
    let was_down = s.menu.look.button_down;
    s.menu.look.button_down = down;
    let pressed = down && !was_down;
    // The recommended-settings review is a panel of its own: keys only.
    if s.menu.review.is_some() {
        s.menu.look.drag = None;
        s.menu.look.hover = None;
        return false;
    }
    let hits = {
        let guard = HITS.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(h) if h.tab == s.menu.look.tab => Some(h.clone()),
            _ => None,
        }
    };
    let Some(hits) = hits else {
        return false;
    };
    if s.menu.look.ask_reset {
        return false;
    }
    let on_screen = (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny);
    let point = if on_screen { reference_point(hits.output, nx, ny) } else { None };
    let mut changed = false;
    let hover = point.and_then(|(x, y)| hover_at(&hits, x, y));
    // The slider held follows the pointer until the button comes up, held to
    // the window's edge when the pointer leaves it.
    if let Some(drag) = s.menu.look.drag {
        if down {
            let clamped = reference_point(hits.output, nx.clamp(0.0, 1.0), ny.clamp(0.0, 1.0));
            if let Some((x, _)) = clamped
                && set_slider(s, drag.item, slider_fraction(x, drag.x0, drag.x1))
            {
                changed = true;
            }
        } else {
            s.menu.look.drag = None;
        }
        if hover != s.menu.look.hover {
            s.menu.look.hover = hover;
            changed = true;
        }
        return changed;
    }
    if hover != s.menu.look.hover {
        s.menu.look.hover = hover;
        changed = true;
    }
    if pressed && let Some((x, y)) = point {
        changed |= click_at(s, &hits, x, y);
    }
    changed
}

/// The picture of `v` for an output `w` x `h`.
fn paint(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 64 || h < 36 {
        return None;
    }
    let mut c = Canvas::new(w, h, v.chinese)?;
    let k = (w as f32 / 1920.0).min(h as f32 / 1080.0);
    let geo = Geo { k, ox: (w as f32 - 1920.0 * k) / 2.0, oy: (h as f32 - 1080.0 * k) / 2.0, text: v.text };
    // The background: the plum gradient (darkest bottom left, lightest top right), see-through.
    {
        let alpha = (255.0 * (1.0 - f32::from(v.see) / 100.0)).round() as u8;
        let (fw, fh) = ((w.max(2) - 1) as f32, (h.max(2) - 1) as f32);
        let px = c.px();
        for y in 0..h as usize {
            let t = y as f32 / fh;
            let (l, r) = (mix_rgb(PLUM_TL, PLUM_BL, t), mix_rgb(PLUM_TR, PLUM_BR, t));
            for x in 0..w as usize {
                let col = mix_rgb(l, r, x as f32 / fw);
                let i = (y * w as usize + x) * 4;
                px[i..i + 4].copy_from_slice(&[col.2, col.1, col.0, alpha]);
            }
        }
    }
    let line_t = geo.s(1.5).max(1.0);
    let tab_font = (TITLE_FACE, geo.px(27.0), 400);
    let heading_font = (HEAD_FACE, geo.px(35.0), 400);
    let label_font = (BODY_FACE, geo.px(24.0), 400);
    let help_font = (BODY_FACE, geo.px(25.0), 400);
    let help_strong = (BODY_FACE, geo.px(25.0), 600);

    // The title and the tabs.
    c.text(geo.x(33.0), geo.y(45.0), &v.title, (TITLE_FACE, geo.px(37.0), 400), WHITE);
    // As Darner's tab bar: a narrow strip over the list's width, each tab a light see-through
    // block as wide as its name, slanted at both sides, the tab shown in gold with dark letters.
    // What does not fit is hidden, faded out where it begins; the strip slides so the tab shown
    // is in sight. The keys that turn the tabs at both ends.
    let (ty0, ty1) = (geo.y(77.0), geo.y(112.0));
    let tmid = (ty0 + ty1) / 2.0;
    let (key_l, key_r) = if v.pad { ("LB", "RB") } else { ("Q", "E") };
    let (room0, room1) = (geo.x(76.0), geo.x(985.0));
    let (pad_x, gap, slant, fade) = (geo.s(15.0), geo.s(6.0), geo.s(6.0), geo.s(56.0));
    let widths: Vec<f32> = v.tabs.iter().map(|n| c.width(n, tab_font) + 2.0 * pad_x).collect();
    let mut starts = Vec::with_capacity(widths.len());
    let mut x = 0.0;
    for wd in &widths {
        starts.push(x);
        x += wd + gap;
    }
    let row_len = x - gap;
    let room = room1 - room0;
    let shown_end = starts[v.tab] + widths[v.tab] + if v.tab + 1 < widths.len() { fade } else { 0.0 };
    let shift = (shown_end - room).max(0.0).min((row_len - room).max(0.0));
    let to_ref = |px: f32| (px - geo.ox) / geo.k;
    let hit_tabs: Vec<(f32, f32)> = (0..v.tabs.len())
        .map(|i| (to_ref(room0 + starts[i] - shift), to_ref(room0 + starts[i] - shift + widths[i])))
        .collect();
    // The strip's ground before the tabs: what hidden parts and the fade go back to.
    let (sx0, sx1) = (0u32, ((room1 + slant * 2.0 + geo.s(400.0)) as u32).min(w));
    let (sy0, sy1) = ((ty0.floor() as u32).saturating_sub(1), (ty1.ceil() as u32 + 1).min(h));
    let ground: Vec<[u8; 4]> = {
        let bits = c.px();
        (sy0..sy1)
            .flat_map(|y| (sx0..sx1).map(move |x| (x, y)))
            .map(|(x, y)| {
                let i = ((y * w + x) * 4) as usize;
                [bits[i], bits[i + 1], bits[i + 2], bits[i + 3]]
            })
            .collect()
    };
    for (i, name) in v.tabs.iter().enumerate() {
        let x0 = room0 + starts[i] - shift;
        let x1 = x0 + widths[i];
        if x1 <= room0 - slant || x0 >= room1 + slant {
            continue;
        }
        let active = i == v.tab;
        let hovered = matches!(v.hover, Some(Hover::Tab(h)) if h == i);
        let (hh, s) = (ty1 - ty0, slant);
        // Both sides lean as "/": the bottom further left than the top.
        let (slab, alpha) = if active { (GOLD, 1.0) } else { (WHITE, if hovered { 0.30 } else { 0.16 }) };
        c.shape((x0 - s, ty0, x1 + s, ty1), slab, alpha, true, |px, py| {
            let off = s * ((py - ty0) / hh - 0.5);
            (x0 - off - px).max(px - (x1 - off)).max(ty0 - py).max(py - ty1)
        });
        let tw = c.width(name, tab_font);
        c.text(x0 + (widths[i] - tw) / 2.0, tmid, name, tab_font, if active { INK } else { WHITE });
    }
    // Past the ends: the ground again; just inside an end with more hidden past it, a fade to it.
    let (hidden_l, hidden_r) = (shift > 0.5, row_len - shift > room + 0.5);
    {
        let out = c.px();
        for y in sy0..sy1 {
            for x in sx0..sx1 {
                let fx = x as f32 + 0.5;
                let back = if fx < room0 || fx > room1 {
                    1.0
                } else if hidden_r && fx > room1 - fade {
                    (fx - (room1 - fade)) / fade
                } else if hidden_l && fx < room0 + fade {
                    ((room0 + fade) - fx) / fade
                } else {
                    0.0
                };
                if back > 0.0 {
                    let g = ground[((y - sy0) * (sx1 - sx0) + (x - sx0)) as usize];
                    let (i, k) = (((y * w + x) * 4) as usize, back.min(1.0));
                    for b in 0..3 {
                        out[i + b] = (f32::from(out[i + b]) * (1.0 - k) + f32::from(g[b]) * k).round() as u8;
                    }
                    // GDI's letters leave the alpha at 0: the ground's is kept.
                    out[i + 3] = g[3].max(out[i + 3]);
                }
            }
        }
    }
    let right_key = (room0 + row_len.min(room) + geo.s(35.0)).min(room1 + geo.s(35.0));
    for (kname, kx) in [(key_l, geo.x(48.0)), (key_r, right_key)] {
        let kf = (HEAD_FACE, geo.px(19.0), 700);
        let kw = c.width(kname, kf);
        let (bw, bh) = ((kw + geo.s(12.0)).max(geo.s(30.0)), geo.s(22.0));
        c.rect(kx - bw / 2.0, tmid - bh / 2.0, kx + bw / 2.0, tmid + bh / 2.0, WHITE, 1.0, true);
        c.text(kx - kw / 2.0, tmid, kname, kf, INK);
    }

    let (top, bottom) = (LIST_TOP, LIST_BOTTOM);
    let ys = &v.layout.bounds;
    let scroll = v.layout.scroll;
    let content_end = ys.last().map_or(top, |&(_, end)| end);
    let (lx0, lx1): (f32, f32) = (33.0, 970.0);
    let arrow_right = 925.0;
    let yes_no = (t("menu.choice.on"), t("menu.choice.off"));
    let mut counter = (0, 0);
    let mut hit_rows: Vec<HitRow> = Vec::new();
    let mut hit_options: Vec<HitOption> = Vec::new();
    for (i, (l, &(y0, y1))) in v.lines.iter().zip(ys).enumerate() {
        if matches!(l, Line::Row { .. }) {
            counter.1 += 1;
            if i == v.picked {
                counter.0 = counter.1;
            }
        }
        let (y0, y1) = (y0 - scroll, y1 - scroll);
        if y0 < top - 0.5 || y1 > bottom + 0.5 {
            continue;
        }
        // A heading is not left at the foot without its first row.
        if matches!(l, Line::Heading(_)) && ys.get(i + 1).is_some_and(|&(_, next)| next - scroll > bottom + 0.5) {
            continue;
        }
        let mid = geo.y((y0 + y1) / 2.0);
        match l {
            Line::Heading(title) => c.text(geo.x(lx0), geo.y(y0 + 35.0), title, heading_font, WHITE),
            Line::Row { label, value, values, control, dim, pending } => {
                let picked = i == v.picked;
                let item = v.items.get(i).copied().flatten();
                let hovered = item.is_some_and(|it| matches!(v.hover, Some(Hover::Row(h) | Hover::Slider(h)) if h == it));
                let ink = if picked { INK } else if *dim { DIM } else { WHITE };
                if picked {
                    c.gradient(geo.x(lx0), geo.y(y0 + 2.0), geo.x(lx1), geo.y(y1 - 2.0), IVORY, LILAC);
                } else {
                    if hovered {
                        c.rect(geo.x(lx0), geo.y(y0 + 2.0), geo.x(lx1), geo.y(y1 - 2.0), WHITE, 0.10, false);
                    }
                    c.rect(geo.x(lx0), geo.y(y1) - line_t, geo.x(950.0), geo.y(y1), WHITE, 0.18, false);
                }
                if *pending {
                    c.disc(geo.x(lx0 + 7.0), mid, geo.s(3.5), GOLD);
                }
                let label = c.fitted(label, label_font, geo.s(490.0));
                c.text(geo.x(lx0 + 16.0), mid, &label, label_font, ink);
                let label_end = geo.x(lx0 + 16.0) + c.width(&label, label_font);
                draw_control(&mut c, geo, *control, value, values, mid, arrow_right, picked, *dim, label_font, label_end, yes_no);
                if let Some(item) = item {
                    let slider = matches!(control, Control::Slider { .. }).then_some((SLIDER_X0 - 12.0, SLIDER_X1 + 14.0));
                    let switch = matches!(control, Control::Switch(_)).then_some((867.0, 944.0));
                    let arrows = (matches!(control, Control::Choice) && values.len() > 1)
                        .then_some((arrow_right - 18.0, arrow_right + 18.0));
                    hit_rows.push(HitRow { item, list: counter.1 - 1, y0, y1, slider, switch, arrows });
                }
            }
        }
    }
    // Where the row picked is in the list, under it at the left: "17 / 24".
    if counter.0 > 0 {
        let (cf, cy) = ((BODY_FACE, geo.px(23.0), 400), geo.y(879.0));
        let here = counter.0.to_string();
        let rest = format!("  /  {}", counter.1);
        c.text(geo.x(lx0), cy, &here, cf, WHITE);
        let hw = c.width(&here, cf);
        c.text(geo.x(lx0) + hw, cy, &rest, cf, DIM);
    }
    // More above or below: a thin light bar at the list's right, as long as the part shown.
    let total = content_end - top;
    if total > bottom - top + 0.5 {
        let (bx0, bx1) = (geo.x(978.0), geo.x(985.0));
        let shown = (bottom - top) / total;
        let t0 = top + (bottom - top) * (scroll / total);
        let t1 = (t0 + (bottom - top) * shown).min(bottom);
        c.rect(bx0, geo.y(t0), bx1, geo.y(t1), WHITE, 0.3, true);
    }

    // The help on the right: the title level with the first heading, a gold line under it,
    // then the text 39 a line.
    let (hx0, hx1): (f32, f32) = (1182.0, 1869.0);
    let mut hy = top;
    c.text(geo.x(hx0), geo.y(hy + 35.0), &v.help_title, heading_font, WHITE);
    c.rect(geo.x(hx0), geo.y(hy + 63.0), geo.x(hx1), geo.y(hy + 63.0) + line_t, GOLD, 0.9, true);
    hy += 109.0;
    let step = 39.0;
    for l in c.wrap(&v.help_text, help_font, geo.s(hx1 - hx0)) {
        c.text(geo.x(hx0), geo.y(hy), &l, help_font, WHITE);
        hy += step;
    }
    if v.options.len() > 1 {
        hy += 18.0;
        c.text(geo.x(hx0), geo.y(hy), &v.words.options, help_strong, WHITE);
        hy += 40.0;
        for (n, (o, current)) in v.options.iter().enumerate() {
            if hy > 960.0 {
                break;
            }
            let hovered = matches!(v.hover, Some(Hover::Option(h)) if h == n);
            if v.choosing == Some(n) {
                c.rect(geo.x(hx0), geo.y(hy - 19.0), geo.x(hx1), geo.y(hy + 19.0), WHITE, 0.25, true);
                c.rect(geo.x(hx0), geo.y(hy - 19.0), geo.x(hx0 + 6.0), geo.y(hy + 19.0), GOLD, 0.9, true);
            } else if hovered {
                c.rect(geo.x(hx0), geo.y(hy - 19.0), geo.x(hx1), geo.y(hy + 19.0), WHITE, 0.12, true);
            }
            let font = if *current { help_strong } else { help_font };
            let shown = c.fitted(o, font, geo.s(hx1 - hx0 - 30.0));
            c.text(geo.x(hx0 + 26.0), geo.y(hy), &shown, font, if *current { IVORY } else { WHITE });
            hit_options.push(HitOption { index: n, y0: hy - 19.0, y1: hy + 19.0 });
            hy += 38.0;
        }
    }
    if !v.notes.is_empty() {
        hy += 18.0;
        for note in &v.notes {
            // A line after a tab: plain help under the pink warning, in white.
            let (warn, plain) = note.split_once('\t').unwrap_or((note.as_str(), ""));
            for (part, ink, f) in [(warn, PINK, (BODY_FACE, geo.px(23.0), 400)), (plain, WHITE, help_font)] {
                for l in c.wrap(part, f, geo.s(hx1 - hx0)) {
                    if hy > 990.0 {
                        break;
                    }
                    c.text(geo.x(hx0), geo.y(hy), &l, f, ink);
                    hy += step;
                }
            }
        }
    }

    // The foot: what the menu says, and the buttons.
    let foot_mid = geo.y(1036.0);
    let foot_px = geo.px(30.0);
    let mut right = geo.x(1884.0);
    for (word, key) in v.words.buttons.iter().rev() {
        right = foot_button(&mut c, geo, right, foot_mid, word, *key, v.pad, foot_px);
        right -= geo.s(36.0);
    }
    if let Some(note) = &v.foot_note {
        let f = (BODY_FACE, geo.px(24.0), 400);
        let beside = right - geo.x(33.0);
        let (mid, room) = if c.width(note, f) <= beside { (foot_mid, beside) } else { (geo.y(990.0), geo.s(1851.0)) };
        let note = c.fitted(note, f, room);
        c.text(geo.x(33.0), mid, &note, f, PINK);
    }

    // Reset the tab? Over all of it.
    if v.ask_reset {
        let shade = (0x14, 0x0F, 0x0C);
        c.rect(0.0, 0.0, w as f32, h as f32, shade, 1.0, true);
        let big = (HEAD_FACE, geo.px(80.0), 400);
        let mut yy = 448.0;
        for l in c.wrap(&v.words.reset_title, big, geo.s(900.0)) {
            c.text(geo.x(480.0), geo.y(yy), &l, big, WHITE);
            yy += 86.0;
        }
        let ly = yy - 86.0 + 53.0;
        c.gradient(geo.x(480.0), geo.y(ly), geo.x(1130.0), geo.y(ly) + geo.s(2.0).max(1.0), GOLD, mix_rgb(GOLD, shade, 0.8));
        let mut ty = ly + 45.0;
        for l in c.wrap(&v.words.reset_text, help_font, geo.s(620.0)) {
            c.text(geo.x(480.0), geo.y(ty), &l, help_font, WHITE);
            ty += 39.0;
        }
        let mut right = geo.x(1884.0);
        right = foot_button(&mut c, geo, right, foot_mid, &v.words.no, 'B', v.pad, foot_px);
        right -= geo.s(36.0);
        foot_button(&mut c, geo, right, foot_mid, &v.words.yes, 'A', v.pad, foot_px);
    }
    // (The probe's miniature layout is not kept for the mouse.)
    if w >= 640 && h >= 360 {
        *HITS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Hits {
            output: (w, h),
            tab: v.tab,
            tabs: hit_tabs,
            rows: hit_rows,
            options: hit_options,
            picked: v.items.get(v.picked).copied().flatten(),
        });
    }
    Some((w, h, c.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests that paint share the recorded layout (`HITS`), so they take turns.
    static PAINT_LOCK: Mutex<()> = Mutex::new(());

    fn paint_lock() -> std::sync::MutexGuard<'static, ()> {
        PAINT_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn untested_tabs() {
        assert_eq!(untested_tab("shadow_soft_shadows"), 1);
        assert_eq!(untested_tab("rt_local_shadows"), 1);
        assert_eq!(untested_tab("water_quality"), 3);
        assert_eq!(untested_tab("texture_distance_hd_models"), 2);
        assert_eq!(untested_tab("object_detail_distance"), 2);
        assert_eq!(untested_tab("lighting_quality"), 0);
    }

    #[test]
    fn the_display_tab_has_the_hdr_and_screen_effect_rows_and_each_is_an_option() {
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display tab");
        let section = |title: &str| display.1.iter().find(|(t, _)| *t == title).map(|(_, keys)| *keys);
        assert_eq!(section("look.section.hdr"), Some(&["hdr", "hdr_paper_white", "hdr_peak_nits"][..]));
        assert_eq!(section("look.section.effects"), Some(&["vignette", "film_grain", "lens_flares"][..]));
        for key in ["hdr", "hdr_paper_white", "hdr_peak_nits", "vignette", "film_grain", "lens_flares", "motion_blur"] {
            assert!(larp_game::settings::SETTINGS.iter().any(|s| s.key == key), "{key} is no option");
            assert!(
                LAYOUT.iter().flat_map(|(_, sections)| sections.iter()).any(|(_, keys)| keys.contains(&key)),
                "{key} has no row"
            );
        }
    }

    #[test]
    fn the_display_tab_has_the_weather_fix_row_and_it_is_an_option() {
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display tab");
        let section = display.1.iter().find(|(title, _)| *title == "look.section.weather").map(|(_, keys)| *keys);
        assert_eq!(section, Some(&["weather_fix"][..]));
        assert!(larp_game::settings::SETTINGS.iter().any(|s| s.key == "weather_fix"), "weather_fix is no option");
        // Its strings are in the catalog (every locale has every English key: `larp_core::i18n`).
        for key in ["look.section.weather", "setting.weather_fix.label", "setting.weather_fix.about"] {
            assert_ne!(larp_core::i18n::text(key), key, "{key} has no text");
        }
    }

    #[test]
    fn controls_tab_includes_keyboard_driving_toggle() {
        let controls = LAYOUT
            .iter()
            .find(|(tab, _)| *tab == "look.tab.controls")
            .expect("controls tab");
        assert!(
            controls
                .1
                .iter()
                .any(|(_, items)| items.contains(&"*keyboard_driving"))
        );
    }

    fn row(label: &str, control: Control) -> Line {
        Line::Row {
            label: label.into(),
            value: "b".into(),
            values: vec!["a".into(), "b".into()],
            control,
            dim: false,
            pending: true,
        }
    }

    fn sample(ask_reset: bool) -> View {
        let lines = vec![
            Line::Heading("H".into()),
            row("one", Control::Choice),
            row("two", Control::Switch(true)),
            Line::Row {
                label: "three".into(),
                value: "150 nits".into(),
                values: vec!["80".into(), "100".into(), "120".into(), "150".into()],
                control: Control::Slider { fraction: 0.75 },
                dim: false,
                pending: false,
            },
        ];
        View {
            layout: ListLayout::new(&lines, 1, 0.0),
            chinese: false,
            title: "NACHO CHEESE SETTINGS".into(),
            tabs: (0..7).map(|i| format!("TAB NUMBER {i}")).collect(),
            tab: 5,
            lines,
            items: vec![None, Some(Item::Text), Some(Item::Style), Some(Item::See)],
            hover: None,
            picked: 1,
            help_title: "T".into(),
            help_text: "some help text that wraps".into(),
            options: vec![("a".into(), true), ("b".into(), false)],
            choosing: None,
            notes: vec!["note\tplain".into()],
            foot_note: Some("pending".into()),
            pad: false,
            ask_reset,
            see: 20,
            text: 1.0,
            words: Words {
                options: "Options".into(),
                buttons: [('Y', "RESET ALL"), ('X', "RESET"), ('T', "TAB"), ('A', "SELECT"), ('B', "BACK")].map(|(k, w)| (w.to_owned(), k)),
                reset_title: "RESET?".into(),
                reset_text: "text".into(),
                yes: "YES".into(),
                no: "NO".into(),
            },
        }
    }

    #[test]
    fn moving_up_from_the_bottom_moves_the_highlight_inside_the_list() {
        use crate::settings::{Opt, SETTINGS, file};
        let mut state = State {
            path: Default::default(),
            file: file::File::parse(""),
            opts: SETTINGS.iter().map(|def| Opt {
                def, wanted: None, running: None, queued: None, title: None, env: None,
            }).collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        // Up on the first Display option wraps to the last one.
        act_on(&mut state, UP);
        let last = view(&mut state);
        assert_eq!(last.layout.bounds[last.picked].1 - last.layout.scroll, LIST_BOTTOM);
        act_on(&mut state, UP);
        let up = view(&mut state);
        assert!(up.picked < last.picked);
        assert_eq!(up.layout.scroll, last.layout.scroll);
        assert!(up.layout.bounds[up.picked].1 - up.layout.scroll < LIST_BOTTOM);

        act_on(&mut state, NEXT_PAGE);
        assert_eq!(view(&mut state).layout.scroll, 0.0);
        act_on(&mut state, PREV_PAGE);
        let back = view(&mut state);
        assert_eq!((back.picked, back.layout.scroll), (up.picked, up.layout.scroll));
    }

    #[test]
    fn scrolling_up_keeps_the_heading_with_its_first_row() {
        let mut lines = vec![row("option", Control::Choice); 24];
        lines[9] = Line::Heading("section".into());
        let bottom = ListLayout::new(&lines, 23, 0.0);
        let up = ListLayout::new(&lines, 10, bottom.scroll);
        assert_eq!(up.bounds[9].0 - up.scroll, LIST_TOP);
        let short = ListLayout::new(&lines[..3], 2, up.scroll);
        assert_eq!(short.scroll, 0.0);
    }

    #[test]
    fn paints() {
        let _turn = paint_lock();
        for ask in [false, true] {
            let (w, h, px) = paint(&sample(ask), 1280, 720).expect("painted");
            assert_eq!(px.len(), (w * h) as usize);
            assert!(px.iter().any(|p| p[3] == 255));
        }
        // The background is see-through.
        let (_, _, px) = paint(&sample(false), 1280, 720).unwrap();
        assert!(px.iter().any(|p| p[3] == 204));
    }

    #[test]
    fn the_tab_shown_is_solid_on_a_see_through_background() {
        let _turn = paint_lock();
        let mut v = sample(false);
        (v.tab, v.see) = (0, 80);
        let (w, _, px) = paint(&v, 1920, 1080).expect("painted");
        // Inside the first tab, left of its name: the gold slab, solid.
        assert_eq!(px[(80 * w + 84) as usize], [GOLD.0, GOLD.1, GOLD.2, 255]);
    }

    fn blank_state() -> State {
        use crate::settings::{Opt, SETTINGS, file};
        let mut state = State {
            path: Default::default(),
            file: file::File::parse(""),
            opts: SETTINGS.iter().map(|def| Opt {
                def, wanted: None, running: None, queued: None, title: None, env: None,
            }).collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        // The tests that walk every tab see the opt-in Lab and Advanced tabs.
        menu::set_test_value(&mut state, lab::LAB_KEY, Some("1"));
        state
    }

    #[test]
    fn sliders_are_the_scaled_options_and_the_numeric_start_rows() {
        let state = blank_state();
        let opt = |key: &str| state.opts.iter().find(|o| o.def.key == key).expect("an option");
        assert!(slider_opt(opt("hdr_paper_white")));
        assert!(slider_opt(opt("hdr_peak_nits")));
        assert!(slider_opt(opt("exposure")));
        assert!(slider_opt(opt("gamma")));
        assert!(slider_opt(opt("fov_third_on_foot")));
        assert!(!slider_opt(opt("resolution")));
        assert!(!slider_opt(opt("upscaler")));
        assert!(!slider_opt(opt("hdr")));
        assert!(!slider_opt(opt("texture_distance_low_mat")), "a tested distance is a choice, not a slider");
        assert!(slider_start("panel_scale"));
        assert!(slider_start("panel_opacity"));
        assert!(slider_start("sensitivity"));
        assert!(!slider_start("panel_color"));
        assert!(!slider_start("controls"));
    }

    #[test]
    fn a_slider_places_its_knob_by_value_and_picks_the_nearest_choice() {
        let state = blank_state();
        let paper = state.opts.iter().find(|o| o.def.key == "hdr_paper_white").expect("option");
        // Default: 150 nits of 80..=500.
        let at_default = opt_fraction(paper);
        assert!((at_default - (150.0 - 80.0) / (500.0 - 80.0)).abs() < 1e-4, "{at_default}");
        assert_eq!(opt_choice_at(paper, at_default), nearest_default_choice(paper));
        assert_eq!(opt_choice_at(paper, 0.0), 0);
        assert_eq!(opt_choice_at(paper, 1.0), paper.def.choices.len() - 1);
        assert_eq!(opt_choice_at(paper, 0.37), opt_choice_at(paper, 0.37));
    }

    #[test]
    fn start_sliders_step_in_number_order_and_map_fractions_both_ways() {
        let order = |key: &str| {
            let i = super::super::extra::start(key).expect("a start row");
            let o = &super::super::extra::STARTS[i];
            (i, start_order(o))
        };
        for key in SLIDER_STARTS {
            let (_, order) = order(key);
            let numbers: Vec<f64> = {
                let i = super::super::extra::start(key).unwrap();
                order.iter().map(|&raw| super::super::extra::STARTS[i].values[raw].0.parse::<f64>().unwrap()).collect()
            };
            assert!(numbers.windows(2).all(|w| w[0] < w[1]), "{key}: {numbers:?}");
            for (at, &raw) in order.iter().enumerate() {
                let f = start_fraction(&order, raw);
                assert!((f - at as f32 / (order.len() - 1) as f32).abs() < 1e-6);
                assert_eq!(start_at(&order, f), raw);
            }
        }
    }

    #[test]
    fn a_click_on_a_slider_sets_the_nearest_choice_and_reset_returns_to_default() {
        use crate::settings::{Opt, SETTINGS, file};
        let mut state = State {
            path: Default::default(),
            file: file::File::parse(""),
            opts: SETTINGS.iter().map(|def| Opt {
                def, wanted: None, running: None, queued: None, title: None, env: None,
            }).collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let paper = state.opts.iter().position(|o| o.def.key == "hdr_paper_white").expect("option");
        let count = state.opts[paper].def.choices.len();
        assert!(set_slider(&mut state, Item::Opt(paper), 1.0));
        assert_eq!(state.opts[paper].wanted, Some(count - 1));
        assert!(!set_slider(&mut state, Item::Opt(paper), 1.0), "the same choice again changes nothing");
        assert!(set_slider(&mut state, Item::Opt(paper), 0.0));
        assert_eq!(state.opts[paper].wanted, Some(0));
        // Reset (Space / X) clears the choice back to the default.
        state.menu.look.tab = 0;
        let list = rows(&tabs(&state)[0]);
        let at = list.iter().position(|&i| i == Item::Opt(paper)).expect("paper row in Display");
        state.menu.look.row = vec![at];
        state.menu.look.tab = 0;
        act_on(&mut state, RESET);
        assert_eq!(state.opts[paper].wanted, None);
    }

    #[test]
    fn the_mouse_layout_lists_tabs_rows_and_the_slider_track() {
        let _turn = paint_lock();
        let v = sample(false);
        let (w, h, _) = paint(&v, 1920, 1080).expect("painted");
        let hits = HITS.lock().unwrap_or_else(|e| e.into_inner()).clone().expect("hits recorded");
        assert_eq!(hits.output, (w, h));
        assert_eq!(hits.tab, v.tab);
        assert_eq!(hits.tabs.len(), v.tabs.len());
        assert_eq!(hits.rows.len(), 3);
        let slider = hits.rows.iter().find(|r| r.item == Item::See).expect("the slider row");
        let (x0, x1) = slider.slider.expect("a slider zone");
        assert!(x0 < SLIDER_X0 && x1 > SLIDER_X1);
        // The middle of the track hovers as the slider; a point off it, as the row.
        let mid = (x0 + x1) / 2.0;
        assert_eq!(hover_at(&hits, mid, (slider.y0 + slider.y1) / 2.0), Some(Hover::Slider(Item::See)));
        assert_eq!(hover_at(&hits, 60.0, (slider.y0 + slider.y1) / 2.0), Some(Hover::Row(Item::See)));
        // A 16:9 output maps the window's middle to the reference's middle.
        let (rx, ry) = reference_point((3840, 2160), 0.5, 0.5).expect("a point");
        assert!((rx - 960.0).abs() < 0.01 && (ry - 540.0).abs() < 0.01, "({rx}, {ry})");
        assert!((slider_fraction(x1 + 100.0, x0, x1) - 1.0).abs() < 1e-6);
        assert_eq!(slider_fraction(x0 - 100.0, x0, x1), 0.0);
    }

    #[test]
    fn the_lab_switch_shows_and_hides_its_tabs_at_once() {
        let mut state = blank_state();
        menu::set_test_value(&mut state, lab::LAB_KEY, None);
        let hidden: Vec<&str> = tabs(&state).iter().map(|t| t.name).collect();
        assert!(!hidden.contains(&"look.tab.lab"));
        assert!(!hidden.contains(&"look.tab.advanced"), "the untested options hide with the Lab");
        assert!(hidden.contains(&"look.tab.tested"), "the tested tab stays");
        // The switch itself is a row of Display's menu section and always there.
        let display = LAYOUT.iter().find(|(tab, _)| *tab == "look.tab.display").expect("display");
        assert!(display.1.iter().any(|(title, keys)| *title == "look.section.menu" && keys.contains(&"*lab")));
        // Turning the stored switch on shows the Lab tab and the untested Advanced tab at once.
        menu::set_test_value(&mut state, lab::LAB_KEY, Some("1"));
        let shown: Vec<&str> = tabs(&state).iter().map(|t| t.name).collect();
        assert!(shown.contains(&"look.tab.lab"));
        assert!(shown.contains(&"look.tab.advanced"));
        let lab_at = shown.iter().position(|&n| n == "look.tab.lab").expect("lab tab");
        let list = rows(&tabs(&state)[lab_at]);
        for i in 0..lab::PROFILE_COUNT {
            assert!(list.contains(&Item::Profile(i)), "profile {i} row");
        }
        assert!(list.contains(&Item::ProfileRestore));
        assert!(list.contains(&Item::Bench));
        assert!(list.contains(&Item::Diag));
        // Turning it off again hides them again.
        menu::set_test_value(&mut state, lab::LAB_KEY, None);
        let hidden_again: Vec<&str> = tabs(&state).iter().map(|t| t.name).collect();
        assert_eq!(hidden_again, hidden);
    }

    #[test]
    fn the_sync_interval_row_is_behind_the_lab_switch() {
        let mut state = blank_state();
        let sync = state.opts.iter().position(|o| o.def.key == "sync_interval").expect("sync_interval option");
        menu::set_test_value(&mut state, lab::LAB_KEY, None);
        let hidden: Vec<Item> = tabs(&state).iter().flat_map(rows).collect();
        assert!(!hidden.contains(&Item::Opt(sync)), "sync interval is hidden while the Lab is off");
        menu::set_test_value(&mut state, lab::LAB_KEY, Some("1"));
        let shown: Vec<Item> = tabs(&state).iter().flat_map(rows).collect();
        assert_eq!(shown.iter().filter(|&&i| i == Item::Opt(sync)).count(), 1, "shown once, in Display's Output");
        let display = &tabs(&state)[0];
        let output = display.sections.iter().find(|s| s.title == "look.section.output").expect("output section");
        assert!(output.items.contains(&Item::Opt(sync)));
    }

    #[test]
    fn every_tab_of_the_menu_paints_and_the_tested_tab_is_its_own() {
        let _turn = paint_lock();
        let mut state = blank_state();
        let all = tabs(&state);
        let names: Vec<&str> = all.iter().map(|t| t.name).collect();
        assert_eq!(
            names,
            vec![
                "look.tab.display",
                "look.tab.graphics",
                "look.tab.controls",
                "look.tab.hud",
                "look.tab.memory",
                "look.tab.lab",
                "look.tab.tested",
                "look.tab.advanced",
                "look.tab.exit"
            ]
        );
        // Every option is in exactly one tab.
        let placed: Vec<Item> = all.iter().flat_map(rows).collect();
        let mut opt_rows: Vec<usize> = placed
            .iter()
            .filter_map(|i| match i {
                Item::Opt(o) => Some(*o),
                _ => None,
            })
            .collect();
        opt_rows.sort_unstable();
        let expected: Vec<usize> = (0..state.opts.len()).collect();
        assert_eq!(opt_rows, expected, "every option has exactly one row");
        for tab in 0..all.len() {
            state.menu.look.tab = tab;
            let mut v = view(&mut state);
            v.tab = tab;
            let (w, h, px) = paint(&v, 1920, 1080).expect("painted");
            assert_eq!(px.len(), (w * h) as usize, "{}", all[tab].name);
        }
    }

    #[test]
    fn the_exit_tab_is_last_and_offers_the_exit_game_button() {
        let _turn = paint_lock();
        let mut state = blank_state();
        let all = tabs(&state);
        let last = all.len() - 1;
        assert_eq!(all[last].name, "look.tab.exit");
        assert_eq!(rows(&all[last]), vec![Item::Exit]);
        state.menu.look.tab = last;
        let v = view(&mut state);
        let label = larp_core::i18n::text("look.exit.label");
        let about = larp_core::i18n::text("look.exit.about");
        assert_ne!(about, "look.exit.about");
        assert_eq!(v.help_title, upper(label, v.chinese));
        assert_eq!(v.help_text, about);
        assert!(v.lines.iter().any(|l| matches!(l, Line::Row { label: l, .. } if l == label)));
        let (w, h, px) = paint(&v, 1280, 720).expect("painted");
        assert_eq!(px.len(), (w * h) as usize);
    }

    fn row_of(state: &State, tab: usize, item: Item) -> Option<usize> {
        let all = tabs(state);
        rows(&all[tab]).iter().position(|&i| i == item)
    }

    #[test]
    fn a_click_on_the_track_sets_a_slider_and_a_click_on_its_label_only_picks_the_row() {
        let _turn = paint_lock();
        let mut state = blank_state();
        let paper = state.opts.iter().position(|o| o.def.key == "hdr_paper_white").expect("option");
        let count = state.opts[paper].def.choices.len();
        let tab = 0;
        let row = row_of(&state, tab, Item::Opt(paper)).expect("row in Display");
        assert!(row > 0, "another row is picked first");
        state.menu.look.tab = tab;
        state.menu.look.row = vec![0; 7];
        // Clicking the label of another row only picks it: no value changes.
        let mode = Item::Start(super::super::extra::start("display_mode").expect("a start row"));
        let mut v = view(&mut state);
        v.tab = tab;
        paint(&v, 1920, 1080).unwrap();
        let hits = HITS.lock().unwrap_or_else(|e| e.into_inner()).clone().expect("hits");
        let mode_hit = hits.rows.iter().find(|r| r.item == mode).expect("display mode is visible");
        assert!(click_at(&mut state, &hits, 100.0, (mode_hit.y0 + mode_hit.y1) / 2.0));
        assert_eq!(state.menu.look.row[tab], row_of(&state, tab, mode).expect("mode row"));
        // The paper slider, scrolled into view: its label changes nothing.
        state.menu.look.row[tab] = row;
        let mut v = view(&mut state);
        v.tab = tab;
        paint(&v, 1920, 1080).unwrap();
        let hits = HITS.lock().unwrap_or_else(|e| e.into_inner()).clone().expect("hits");
        let hit = hits.rows.iter().find(|r| r.item == Item::Opt(paper)).expect("hit row");
        let (x0, x1) = hit.slider.expect("slider zone");
        let mid = (hit.y0 + hit.y1) / 2.0;
        let _ = click_at(&mut state, &hits, 100.0, mid);
        assert_eq!(state.opts[paper].wanted, None);
        assert!(state.menu.look.drag.is_none());
        // On the track at its right end: the last choice, held for a drag.
        assert!(click_at(&mut state, &hits, x1 - 1.0, mid));
        assert_eq!(state.opts[paper].wanted, Some(count - 1));
        assert!(matches!(state.menu.look.drag, Some(Drag { item: Item::Opt(p), .. }) if p == paper));
        // The knob at the left end: the first choice.
        assert!(click_at(&mut state, &hits, x0 + 1.0, mid));
        assert_eq!(state.opts[paper].wanted, Some(0));
    }

    #[test]
    fn picking_another_row_closes_the_value_list_and_see_moves_by_its_slider() {
        let _turn = paint_lock();
        let mut state = blank_state();
        let mode = super::super::extra::start("display_mode").expect("a start row");
        let row = row_of(&state, 0, Item::Start(mode)).expect("row in Display");
        state.menu.look.tab = 0;
        state.menu.look.row = vec![row; 7];
        state.menu.look.choosing = Some(1);
        let mut v = view(&mut state);
        v.tab = 0;
        paint(&v, 1920, 1080).unwrap();
        let hits = HITS.lock().unwrap_or_else(|e| e.into_inner()).clone().expect("hits");
        // Click another row: picked, and the list that was open is closed.
        let other = hits.rows.iter().find(|r| r.item != Item::Start(mode)).expect("another row");
        assert!(click_at(&mut state, &hits, 100.0, (other.y0 + other.y1) / 2.0));
        assert_eq!(state.menu.look.choosing, None);
        // The panel's see-through slider: both ends, and its state is a slider's.
        assert!(item_is_slider(&state, Item::See));
        assert!(set_slider(&mut state, Item::See, 1.0));
        assert_eq!(menu::see(&state), *menu::SEES.last().unwrap());
        assert!(!set_slider(&mut state, Item::See, 1.0));
        assert!(set_slider(&mut state, Item::See, 0.0));
        assert_eq!(menu::see(&state), menu::SEES[0]);
    }

    #[test]
    fn the_advanced_tab_carries_the_untested_note_and_sliders_clamp_at_their_ends() {
        let mut state = blank_state();
        assert_eq!(tabs(&state)[7].name, "look.tab.advanced");
        state.menu.look.tab = 7;
        let v = view(&mut state);
        assert!(v.notes.iter().any(|n| n.contains(t("menu.page_about.untested"))), "{:?}", v.notes);
        // A slider stops at its ends on the keyboard too.
        let paper = state.opts.iter().position(|o| o.def.key == "hdr_paper_white").expect("option");
        let count = state.opts[paper].def.choices.len();
        state.menu.look.tab = 0;
        let row = row_of(&state, 0, Item::Opt(paper)).expect("row");
        state.menu.look.row = vec![row; 7];
        state.opts[paper].wanted = Some(count - 1);
        act_on(&mut state, RIGHT);
        assert_eq!(state.opts[paper].wanted, Some(count - 1), "RIGHT at the top stays");
        state.opts[paper].wanted = Some(0);
        act_on(&mut state, LEFT);
        assert_eq!(state.opts[paper].wanted, Some(0), "LEFT at the bottom stays");
    }

    /// A picture of the look in `LARP_MENU_SHOT` (a .ppm file), to compare with Darner's.
    #[test]
    #[ignore = "writes a picture; run with LARP_MENU_SHOT"]
    fn look_picture() {
        let _turn = paint_lock();
        let Some(path) = std::env::var_os("LARP_MENU_SHOT") else { return };
        let (w, h, px) = paint(&sample(false), 1920, 1080).unwrap();
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in px {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, ppm).unwrap();
    }

    /// Pictures of every tab with the real options, in `LARP_MENU_SHOT_DIR`
    /// (one .ppm each).
    #[test]
    #[ignore = "writes pictures; run with LARP_MENU_SHOT_DIR"]
    fn menu_pictures() {
        let Some(dir) = std::env::var_os("LARP_MENU_SHOT_DIR") else { return };
        let _turn = paint_lock();
        let mut state = blank_state();
        for (key, wanted) in [
            ("hdr", Some(1)),
            ("hdr_paper_white", Some(4)),
            ("exposure", Some(8)),
            ("hdr_peak_nits", Some(3)),
            ("gamma", Some(17)),
            ("upscaler", Some(2)),
            ("frame_generation", Some(1)),
        ] {
            let o = state.opts.iter().position(|o| o.def.key == key).expect("option");
            let wanted = wanted.map(|i| i.min(state.opts[o].def.choices.len() - 1));
            state.opts[o].wanted = wanted;
        }
        let all = tabs(&state);
        for (tab, t_) in all.iter().enumerate() {
            state.menu.look.tab = tab;
            state.menu.look.row = vec![0; all.len()];
            let list = rows(t_);
            state.menu.look.row[tab] = 1.min(list.len().saturating_sub(1));
            let mut v = view(&mut state);
            v.tab = tab;
            let (w, h, px) = paint(&v, 1920, 1080).unwrap();
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            for p in px {
                ppm.extend_from_slice(&p[..3]);
            }
            std::fs::write(std::path::Path::new(&dir).join(format!("tab-{tab}-{}.ppm", t_.name.replace('.', "_"))), ppm).unwrap();
        }
    }
}
