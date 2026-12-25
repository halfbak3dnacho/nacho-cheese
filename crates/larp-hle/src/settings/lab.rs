//! Nacho Lab: the opt-in developer tab of the F10 menu.
//!
//! The switch row in Display (kept in `menu_style.ini` as `nacho_lab = 1`,
//! `LARP_MENU_LAB=1` forces it) shows the Nacho Lab tab and the untested
//! Advanced tab at once and hides them again when turned off. The tab holds:
//! - ten live performance profiles, Max Low through Max High, each changing a
//!   bundle of settings through the menu's own change path (so every value is
//!   saved to `settings.ini` and applied live or at the title's frame reset,
//!   the same as changing the rows one by one), with a one-time backup of
//!   the pre-preset values and a restore row;
//! - the 10-second frame-time benchmark (`larp_gpu::overlay::perf`);
//! - the layer diagnostics report.
//!
//! Settings fixed by an environment variable are skipped by the profiles,
//! as the menu cannot change them.

use larp_core::i18n;

use super::menu;
use super::State;

/// The menu file's key of the Lab switch row.
pub(super) const LAB_KEY: &str = "nacho_lab";
/// The menu file's marker that the profiles' pre-preset values were saved.
const BACKUP_MARKER: &str = "nacho_profile_backup";
const BACKUP_PREFIX: &str = "nacho_profile_backup_";

/// The names of the profiles, in menu order (also their locale key stems).
pub(super) const PROFILE_KEYS: [&str; 10] = [
    "max_low",
    "ultra_low",
    "very_low",
    "low",
    "medium",
    "standard",
    "high",
    "very_high",
    "ultra_high",
    "max_high",
];
pub(super) const PROFILE_COUNT: usize = PROFILE_KEYS.len();

/// How `LARP_MENU_LAB`'s value is read: on for `1`/`on`/`true`/`yes`
/// (trimmed, any case); everything else leaves the switch in charge.
fn env_flag(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        let v = v.trim();
        v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes")
    })
}

/// Whether `LARP_MENU_LAB` forces the Lab on (read once).
fn env_forced() -> bool {
    #[cfg(test)]
    {
        false
    }
    #[cfg(not(test))]
    {
        static FORCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *FORCED.get_or_init(|| env_flag(std::env::var("LARP_MENU_LAB").ok().as_deref()))
    }
}

/// Whether the Lab switch row is stored as on in the menu's file.
pub(super) fn switch_on(s: &State) -> bool {
    menu::value(s, LAB_KEY).as_deref() == Some("1")
}

/// Whether the Lab tab and the untested Advanced tab are shown now.
pub(super) fn enabled(s: &State) -> bool {
    env_forced() || switch_on(s)
}

/// Turns the Lab on or off at once, kept in the menu's file.
pub(super) fn set_switch(s: &mut State, on: bool) {
    if on == enabled(s) {
        return;
    }
    if on {
        menu::set_value(s, LAB_KEY, Some("1"));
        s.menu.note = Some(i18n::text("look.lab.switch.enabled").to_owned());
        println!("settings       menu: nacho_lab -> on");
    } else if env_forced() {
        // The stored switch goes off, but the environment keeps the Lab on this run.
        menu::set_value(s, LAB_KEY, None);
        s.menu.note = Some(i18n::text("look.lab.switch.forced").to_owned());
        println!("settings       menu: nacho_lab -> off (forced on by LARP_MENU_LAB this run)");
    } else {
        menu::set_value(s, LAB_KEY, None);
        s.menu.note = Some(i18n::text("look.lab.switch.disabled").to_owned());
        println!("settings       menu: nacho_lab -> off");
    }
}

/// The switch's row toggled.
pub(super) fn toggle(s: &mut State) {
    let on = !enabled(s);
    set_switch(s, on);
}

pub(super) fn label(profile: usize) -> String {
    i18n::text(&format!("look.profile.{}.label", PROFILE_KEYS[profile])).to_owned()
}

pub(super) fn about(profile: usize) -> String {
    i18n::text(&format!("look.profile.{}.about", PROFILE_KEYS[profile])).to_owned()
}

/// The title's quality words, by tier (0 low, 1 medium, 2 high, 3 ultra).
const QUALITY: [&str; 4] = ["low", "medium", "high", "ultra"];
const QUALITY_NUMBER: [&str; 4] = ["0", "1", "2", "3"];

/// Every quality-enum field the profiles set, at the profile's tier.
const QUALITY_FIELDS: &[&str] = &[
    "directional_shadow_quality",
    "global_illumination_quality",
    "lighting_quality",
    "local_shadow_quality",
    "mirror_quality",
    "particle_quality",
    "reflection_quality",
    "subsurface_scatter_quality",
    "tessellation",
    "texture_quality",
    "volumetrics_quality",
    "water_quality",
    "alpha_transmission",
    "decal_quality",
    "deepsurface_quality",
    "fur_display_quality",
    "hair_simulation_quality",
    "pom_quality",
    "shadow_alpha_shadow_quality",
    "shadow_grass_shadows",
    "shadow_soft_shadows",
    "tree_quality",
    "imposter_quality",
    "volumetrics_lighting_quality",
    "water_lighting_quality",
    "water_simulation_quality",
    "water_surface_wave_sim_quality",
    "water_tessellation_quality",
    "timecycle_quality",
    "texture_streaming_quality",
    "people_texture_limit",
    "people_props_texture_limit",
    "vehicle_texture_limit",
    "weapon_texture_limit",
];

const QUALITY_TIER: [usize; PROFILE_COUNT] = [0, 0, 0, 0, 1, 2, 3, 3, 3, 3];

const UPSCALER_MODE: [&str; PROFILE_COUNT] = [
    "ultra performance",
    "ultra performance",
    "performance",
    "balanced",
    "quality",
    "ultra quality",
    "native",
    "native",
    "native",
    "native",
];
const TEXTURE_DETAIL: [&str; PROFILE_COUNT] = [
    "2 levels down",
    "2 levels down",
    "2 levels down",
    "1 level down",
    "full",
    "full",
    "full",
    "full",
    "full",
    "full",
];
const VRS: [&str; PROFILE_COUNT] = ["on", "on", "on", "on", "off", "off", "off", "off", "off", "off"];
const SHADOW_EXTRAS: [&str; PROFILE_COUNT] = ["off", "off", "off", "off", "on", "on", "on", "on", "on", "on"];
const VOLUME_FULL_RES: [&str; PROFILE_COUNT] = ["off", "off", "off", "off", "off", "on", "on", "on", "on", "on"];

const DIRECTIONAL_SS_SHADOW: [&str; PROFILE_COUNT] = ["0", "0", "0", "0", "1", "2", "3", "3", "3", "3"];
const WORLD_HEIGHT_SHADOW: [&str; PROFILE_COUNT] = ["0", "0", "0", "0", "1", "2", "3", "3", "3", "3"];

const OBJECT_DETAIL_DISTANCE: [&str; PROFILE_COUNT] = ["0.25", "0.25", "0.5", "0.75", "1", "1.5", "2", "2", "4", "4"];
const GRASS_LOD: [&str; PROFILE_COUNT] = ["0.25", "0.25", "0.5", "0.75", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_ALL: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.5", "0.75", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_HIGH_MAT: [&str; PROFILE_COUNT] = ["0.0625", "0.125", "0.25", "0.5", "0.5", "1", "1", "1", "1", "1"];
const TEXTURE_DISTANCE_MEDIUM_MAT: [&str; PROFILE_COUNT] = ["0.125", "0.25", "0.5", "0.75", "1", "1", "2", "2", "2", "2"];
const TEXTURE_DISTANCE_LOW_MAT: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.75", "1", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_BUILDINGS: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.75", "1", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_OBJECTS: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.75", "1", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_HD_MODELS: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.75", "1", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_LONE_HD: [&str; PROFILE_COUNT] = ["0.25", "0.5", "0.75", "1", "1", "1.5", "2", "2", "4", "4"];
const TEXTURE_DISTANCE_DISTANT: [&str; PROFILE_COUNT] = ["0.5", "0.5", "1", "1", "1.5", "2", "3", "3", "4", "8"];
const TEXTURE_DISTANCE_FAR_1: [&str; PROFILE_COUNT] = ["1", "1", "2", "2", "3", "4", "6", "8", "8", "16"];
const TEXTURE_DISTANCE_FAR_2: [&str; PROFILE_COUNT] = ["2", "2", "4", "4", "6", "8", "12", "12", "16", "32"];
const TEXTURE_DISTANCE_FAR_3: [&str; PROFILE_COUNT] = ["4", "4", "8", "8", "12", "16", "24", "24", "32", "64"];
const TEXTURE_DISTANCE_FAR_4: [&str; PROFILE_COUNT] = ["8", "8", "16", "16", "24", "32", "48", "48", "64", "128"];
const DECORATION_TEXTURE_SHIFT: [&str; PROFILE_COUNT] = ["3", "3", "2", "1", "0", "0", "0", "0", "0", "0"];
const SMALL_CULL_THRESHOLD: [&str; PROFILE_COUNT] = ["4", "4", "2", "1", "0.5", "0", "0", "0", "0", "0"];
const TEXTURE_UPGRADES_A_FRAME: [&str; PROFILE_COUNT] = ["1", "2", "2", "5", "5", "10", "20", "20", "40", "40"];
const LENS_FLARES_RES: [&str; PROFILE_COUNT] = ["4", "4", "3", "2", "1", "0", "0", "0", "0", "0"];
const VEHICLE_HD_COUNT: [&str; PROFILE_COUNT] = ["0", "1", "2", "2", "3", "4", "6", "6", "8", "8"];
const VEHICLE_LOD_BIAS: [&str; PROFILE_COUNT] = ["-1", "-1", "-0.5", "-0.5", "0", "0", "0.5", "0.5", "1", "1"];
const SSRO_SAMPLES: [&str; PROFILE_COUNT] = ["1", "1", "1", "2", "2", "4", "8", "8", "8", "8"];
const WATER_REFLECTION_X: [&str; PROFILE_COUNT] = ["256", "256", "256", "512", "512", "1024", "1024", "2048", "2048", "2048"];
const WATER_REFLECTION_Y: [&str; PROFILE_COUNT] = ["128", "128", "128", "256", "256", "512", "512", "1024", "1024", "1024"];

/// `key` and its per-profile values, as (key, value) pairs for one profile.
fn push_profile(v: &mut Vec<(&'static str, &'static str)>, key: &'static str, values: &[&'static str; PROFILE_COUNT], profile: usize) {
    v.push((key, values[profile]));
}

/// The settings one profile changes, in a stable order. Every target is a
/// live setting (`When::Now` or `When::Reset`), never a next-start one.
pub(super) fn targets(profile: usize) -> Vec<(&'static str, &'static str)> {
    let tier = QUALITY_TIER[profile];
    let mut v: Vec<(&'static str, &'static str)> = Vec::with_capacity(72);
    // The layer's own picture options (live: the renderer's frame reset and the streamed textures).
    push_profile(&mut v, "upscaler_mode", &UPSCALER_MODE, profile);
    push_profile(&mut v, "texture_detail", &TEXTURE_DETAIL, profile);
    // The title's quality fields.
    for &key in QUALITY_FIELDS {
        v.push((key, QUALITY[tier]));
    }
    v.push(("graphics_quality_preset", QUALITY_NUMBER[tier]));
    push_profile(&mut v, "directional_screen_space_shadow_quality", &DIRECTIONAL_SS_SHADOW, profile);
    push_profile(&mut v, "world_height_shadow_quality", &WORLD_HEIGHT_SHADOW, profile);
    // Shadows and optional effects.
    for key in [
        "shadow_alpha_tinted_shadows",
        "shadow_long_shadows",
        "shadow_particle_shadows",
        "tree_tessellation_enabled",
        "water_reflection_ssr",
    ] {
        push_profile(&mut v, key, &SHADOW_EXTRAS, profile);
    }
    push_profile(&mut v, "vrs_enabled", &VRS, profile);
    push_profile(&mut v, "volumetrics_raymarch_resolution_unclamped", &VOLUME_FULL_RES, profile);
    // Distances, LOD and streaming.
    for (key, table) in [
        ("object_detail_distance", &OBJECT_DETAIL_DISTANCE),
        ("grass_lod", &GRASS_LOD),
        ("texture_distance_all", &TEXTURE_DISTANCE_ALL),
        ("texture_distance_high_mat", &TEXTURE_DISTANCE_HIGH_MAT),
        ("texture_distance_medium_mat", &TEXTURE_DISTANCE_MEDIUM_MAT),
        ("texture_distance_low_mat", &TEXTURE_DISTANCE_LOW_MAT),
        ("texture_distance_buildings", &TEXTURE_DISTANCE_BUILDINGS),
        ("texture_distance_objects", &TEXTURE_DISTANCE_OBJECTS),
        ("texture_distance_hd_models", &TEXTURE_DISTANCE_HD_MODELS),
        ("texture_distance_lone_hd", &TEXTURE_DISTANCE_LONE_HD),
        ("texture_distance_distant", &TEXTURE_DISTANCE_DISTANT),
        ("texture_distance_far_1", &TEXTURE_DISTANCE_FAR_1),
        ("texture_distance_far_2", &TEXTURE_DISTANCE_FAR_2),
        ("texture_distance_far_3", &TEXTURE_DISTANCE_FAR_3),
        ("texture_distance_far_4", &TEXTURE_DISTANCE_FAR_4),
        ("decoration_texture_shift", &DECORATION_TEXTURE_SHIFT),
        ("small_cull_threshold", &SMALL_CULL_THRESHOLD),
        ("texture_upgrades_a_frame", &TEXTURE_UPGRADES_A_FRAME),
        ("lens_flares_screen_res_div_exponent", &LENS_FLARES_RES),
        ("vehicle_hd_count", &VEHICLE_HD_COUNT),
        ("vehicle_lod_bias", &VEHICLE_LOD_BIAS),
        ("ssro_sample_count", &SSRO_SAMPLES),
        ("water_reflection_res_x", &WATER_REFLECTION_X),
        ("water_reflection_res_y", &WATER_REFLECTION_Y),
    ] {
        push_profile(&mut v, key, table, profile);
    }
    v
}

/// Settings fixed by the environment are the rows the menu cannot change.
fn fixed(s: &State, index: usize) -> bool {
    s.opts[index].env.is_some()
}

fn key_index(s: &State, key: &str) -> Option<usize> {
    s.opts.iter().position(|o| o.def.key == key)
}

fn backup_key(key: &str) -> String {
    format!("{BACKUP_PREFIX}{key}")
}

pub(super) fn backup_available(s: &State) -> bool {
    menu::value(s, BACKUP_MARKER).as_deref() == Some("1")
}

/// Every distinct key the profiles touch, in first-seen order.
fn all_keys() -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = Vec::new();
    for p in 0..PROFILE_COUNT {
        for (k, _) in targets(p) {
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
    }
    keys
}

/// Whether every applicable setting holds the profile's value (settings
/// fixed by the environment are ignored, as the profiles leave them alone).
pub(super) fn active(s: &State, profile: usize) -> bool {
    if profile >= PROFILE_COUNT {
        return false;
    }
    let mut any = false;
    for (key, value) in targets(profile) {
        let Some(index) = key_index(s, key) else { continue };
        if fixed(s, index) {
            continue;
        }
        let Some(pick) = super::parse(s.opts[index].def, value) else { continue };
        any = true;
        if s.opts[index].wanted != pick {
            return false;
        }
    }
    any
}

/// Applies one profile live through the menu's own change path. The first
/// time, every profile setting's current value is saved in the menu's file
/// so [`restore`] can put the pre-preset state back exactly. Returns the
/// number of settings the profile changes (fixed-by-environment ones skipped).
pub(super) fn apply(s: &mut State, profile: usize) -> usize {
    if profile >= PROFILE_COUNT {
        return 0;
    }
    let mut changes: Vec<(usize, super::Pick)> = Vec::new();
    for (key, value) in targets(profile) {
        let Some(index) = key_index(s, key) else { continue };
        if fixed(s, index) {
            continue;
        }
        let Some(pick) = super::parse(s.opts[index].def, value) else { continue };
        changes.push((index, pick));
    }
    if changes.is_empty() {
        s.menu.note = Some(i18n::text("look.profile.none").to_owned());
        return 0;
    }
    if !backup_available(s) {
        for key in all_keys() {
            let Some(index) = key_index(s, key) else { continue };
            if fixed(s, index) {
                continue;
            }
            let opt = &s.opts[index];
            let previous = opt
                .wanted
                .map_or_else(|| "default".to_owned(), |i| opt.def.choices[i].text.to_owned());
            menu::set_value(s, &backup_key(key), Some(&previous));
        }
        menu::set_value(s, BACKUP_MARKER, Some("1"));
    }
    for (index, pick) in &changes {
        menu::change(s, *index, *pick);
    }
    let name = label(profile);
    s.menu.note = Some(i18n::format("look.profile.applied", &[&name]));
    println!("settings       profile: {} applied, {} settings", PROFILE_KEYS[profile], changes.len());
    changes.len()
}

/// Puts back every setting captured before the first profile was applied,
/// then forgets the backup. False when there was nothing saved.
pub(super) fn restore(s: &mut State) -> bool {
    if !backup_available(s) {
        s.menu.note = Some(i18n::text("look.profile.no_backup").to_owned());
        return false;
    }
    let mut restored = 0usize;
    for key in all_keys() {
        let Some(value) = menu::value(s, &backup_key(key)) else { continue };
        let Some(index) = key_index(s, key) else { continue };
        let Some(pick) = super::parse(s.opts[index].def, &value) else { continue };
        if s.opts[index].wanted != pick {
            menu::change(s, index, pick);
        }
        restored += 1;
    }
    for key in all_keys() {
        menu::set_value(s, &backup_key(key), None);
    }
    menu::set_value(s, BACKUP_MARKER, None);
    s.menu.note = Some(i18n::text("look.profile.restored").to_owned());
    println!("settings       profile: restored {restored} settings");
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Opt, file};
    use larp_game::settings::{SETTINGS, When};

    fn blank_state(dir: &std::path::Path) -> State {
        State {
            path: dir.join("settings.ini"),
            file: file::File::parse(""),
            opts: SETTINGS
                .iter()
                .map(|def| Opt {
                    def,
                    wanted: None,
                    running: None,
                    queued: None,
                    title: None,
                    env: None,
                })
                .collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        }
    }

    #[test]
    fn the_lab_env_flag_is_strict() {
        assert!(!env_flag(None));
        assert!(!env_flag(Some("")));
        assert!(!env_flag(Some("0")));
        assert!(!env_flag(Some("off")));
        assert!(!env_flag(Some("2")));
        assert!(env_flag(Some("1")));
        assert!(env_flag(Some(" on ")));
        assert!(env_flag(Some("TRUE")));
        assert!(env_flag(Some("Yes")));
    }

    #[test]
    fn the_lab_switch_is_live_and_kept_in_the_menu_file() {
        let dir = std::env::temp_dir().join(format!("larp-lab-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let mut s = blank_state(&dir);
        assert!(!enabled(&s));
        set_switch(&mut s, true);
        assert!(enabled(&s));
        assert!(switch_on(&s));
        let file = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        assert!(file.contains("nacho_lab = 1"), "{file:?}");
        toggle(&mut s);
        assert!(!enabled(&s));
        assert!(!switch_on(&s));
        let file = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        assert!(!file.contains("nacho_lab"), "{file:?}");
        // Turning it on when it is already on changes nothing.
        set_switch(&mut s, false);
        assert!(!enabled(&s));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_profile_target_is_a_valid_live_setting() {
        assert_eq!(PROFILE_COUNT, 10);
        for profile in 0..PROFILE_COUNT {
            let targets = targets(profile);
            assert!(targets.len() >= 65, "{} has only {} targets", PROFILE_KEYS[profile], targets.len());
            let mut seen: Vec<&str> = Vec::new();
            for (key, value) in &targets {
                assert!(!seen.contains(key), "{}: {key} listed twice", PROFILE_KEYS[profile]);
                seen.push(key);
                let setting = SETTINGS
                    .iter()
                    .find(|s| s.key == *key)
                    .unwrap_or_else(|| panic!("{}: {key} is no option", PROFILE_KEYS[profile]));
                assert!(
                    matches!(setting.when, When::Now | When::Reset),
                    "{key} is not live: {:?}",
                    setting.when
                );
                assert!(
                    super::super::parse(setting, value).is_some(),
                    "{key} does not offer {value:?}"
                );
            }
        }
    }

    #[test]
    fn the_profiles_move_in_one_direction() {
        let name = |profile: usize, key: &str| {
            targets(profile)
                .into_iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v)
                .unwrap_or_else(|| panic!("{key} missing"))
        };
        // Render scale grows up the ladder; texture detail reaches full.
        assert_eq!(name(0, "upscaler_mode"), "ultra performance");
        assert_eq!(name(6, "upscaler_mode"), "native");
        assert_eq!(name(0, "texture_detail"), "2 levels down");
        assert_eq!(name(6, "texture_detail"), "full");
        // Detail distances do not shrink going up.
        let distance = |p: usize, k: &str| name(p, k).parse::<f64>().unwrap();
        for key in ["object_detail_distance", "texture_distance_all", "texture_distance_far_4"] {
            for p in 1..PROFILE_COUNT {
                assert!(
                    distance(p, key) >= distance(p - 1, key),
                    "{key} drops from {} to {}",
                    PROFILE_KEYS[p - 1],
                    PROFILE_KEYS[p]
                );
            }
        }
        // Every profile is distinct: its target list differs from every other.
        for a in 0..PROFILE_COUNT {
            for b in (a + 1)..PROFILE_COUNT {
                assert_ne!(targets(a), targets(b), "{} and {} are the same", PROFILE_KEYS[a], PROFILE_KEYS[b]);
            }
        }
    }

    #[test]
    fn a_profile_applies_live_and_restores_the_pre_preset_values() {
        let dir = std::env::temp_dir().join(format!("larp-lab-preset-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let mut s = blank_state(&dir);
        // A user value before any preset: frame_rate at 60 (index 2).
        let frame = s.opts.iter().position(|o| o.def.key == "frame_rate").unwrap();
        s.opts[frame].wanted = Some(2);
        s.opts[frame].running = Some(2);
        assert!(!active(&s, 0));
        assert!(!backup_available(&s));
        let changed = apply(&mut s, 0);
        assert!(changed >= 65);
        assert!(backup_available(&s));
        assert!(active(&s, 0));
        assert!(!active(&s, 6));
        let opt = |s: &State, key: &str| -> Option<usize> {
            s.opts.iter().find(|o| o.def.key == key).and_then(|o| o.wanted)
        };
        assert_eq!(name_choice(&s, "graphics_quality_preset"), Some(0));
        assert_eq!(name_choice(&s, "ssro_sample_count"), Some(0)); // 1 sample
        assert_eq!(name_choice(&s, "upscaler_mode"), Some(5)); // ultra performance
        assert_eq!(name_choice(&s, "texture_detail"), Some(2)); // 2 levels down
        // Frame rate is not part of any profile and stays as the user set it.
        assert_eq!(opt(&s, "frame_rate"), Some(2));
        // The file was written: settings.ini names the preset's values.
        let text = std::fs::read_to_string(&s.path).expect("settings written");
        assert!(text.contains("ssro_sample_count = 1"), "{text}");
        // A second profile keeps the original backup (frame_rate untouched),
        // then restore puts every pre-preset value back.
        apply(&mut s, 6);
        assert!(active(&s, 6));
        assert!(!active(&s, 0));
        assert!(restore(&mut s));
        assert!(!backup_available(&s));
        for key in all_keys() {
            assert_eq!(opt(&s, key), None, "{key} was not restored");
        }
        assert_eq!(opt(&s, "frame_rate"), Some(2));
        assert!(!restore(&mut s), "nothing left to restore");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn name_choice(s: &State, key: &str) -> Option<usize> {
        s.opts.iter().find(|o| o.def.key == key).and_then(|o| o.wanted)
    }
}
