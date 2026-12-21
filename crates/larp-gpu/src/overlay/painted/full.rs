//! The full performance panel (F9's second press): a card in the small panel's style — the frame
//! rate as the headline, a graph of the last 120 frames, the last minute's lows, what holds the
//! frame rate back in plain words, and the meters that matter (GPU, VRAM, RAM, copies, pipelines).

use super::canvas::{Align, Canvas};
use super::paint::{O_CYAN, O_GOLD, O_LABEL, O_VALUE, O_WARN, O_WHITE, Snapshot};

/// The reference's height: layouts are drawn for a screen of this many pixels and scaled to the
/// screen's own.
const REF_H: f32 = 941.0;
/// The card's width in reference units.
const W: f32 = 330.0;
/// The margin at the card's sides, in reference units.
const PAD: f32 = 16.0;
const INNER: f32 = W - 2.0 * PAD;
/// The frames the graph shows.
const GRAPH_FRAMES: usize = 120;
/// The tallest the card is drawn before it is cut to what it used.
const MAX_H: f32 = 560.0;

/// Reference units to pixels for a screen `height` high.
fn scale(height: u32) -> f32 {
    (height as f32 / REF_H).max(0.5)
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1u32 << 30)
}

/// A text at `x` (reference units) with its middle at `mid`, `size` units high; the width it
/// takes in units.
#[allow(clippy::too_many_arguments)]
fn text(c: &mut Canvas, k: f32, x: f32, mid: f32, size: f32, weight: i32, colour: [u8; 3], alpha: f32, s: &str) -> f32 {
    // The canvas draws bold text up to 18 units larger (figures); taller bold text (the hero
    // figures) keeps its size, so only the small bold texts sit a little higher.
    let enlarged = weight >= 600 && size <= 18.0;
    let drawn = if enlarged { size * super::canvas::FIGURES } else { size };
    let lift = if enlarged { 1.5 } else { 0.0 };
    c.text(x * k, (mid - lift - drawn * 0.62) * k, size * k, weight, colour, alpha, Align::Left, s) / k
}

fn text_width(c: &mut Canvas, k: f32, size: f32, weight: i32, s: &str) -> f32 {
    c.width(size * k, weight, s) / k
}

/// A text ending at `right` with its middle at `mid`; the width it takes in units.
#[allow(clippy::too_many_arguments)]
fn text_right(c: &mut Canvas, k: f32, right: f32, mid: f32, size: f32, weight: i32, colour: [u8; 3], alpha: f32, s: &str) -> f32 {
    let w = text_width(c, k, size, weight, s);
    text(c, k, right - w, mid, size, weight, colour, alpha, s);
    w
}

/// `s` cut with "…" to fit `room` reference units.
fn fit(c: &mut Canvas, k: f32, s: &str, size: f32, weight: i32, room: f32) -> String {
    if text_width(c, k, size, weight, s) <= room {
        return s.to_owned();
    }
    let mut cut: Vec<char> = s.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let candidate: String = cut.iter().collect::<String>() + "…";
        if text_width(c, k, size, weight, &candidate) <= room {
            return candidate;
        }
    }
    "…".to_owned()
}

/// A bar `fraction` full: the rest a faint ground.
#[allow(clippy::too_many_arguments)]
fn bar(c: &mut Canvas, k: f32, x: f32, y: f32, width: f32, height: f32, fraction: f32, fill: [u8; 3]) {
    c.fill(x * k, y * k, width * k, height * k, O_WHITE, 0.18);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        c.fill(x * k, y * k, width * f * k, height * k, fill, 0.95);
    }
}

/// The full panel painted for `s`: its width and height in pixels, scaled like the small panel.
pub(super) fn paint(s: &Snapshot) -> Canvas {
    let k = scale(s.height) * super::super::panels::scale();
    let w = (W * k).ceil().max(1.0) as u32;
    let h = (MAX_H * k).ceil().max(1.0) as u32;
    let mut c = Canvas::new(w, h);
    c.k = k;
    let mut y = 0.0f32;
    let right = W - PAD;

    // The title, then the rate as the hero figure with the frame time beside it.
    text(&mut c, k, PAD, y + 15.0, 11.0, 600, O_LABEL, 0.95, "NACHO CHEESE");
    text_right(&mut c, k, right, y + 15.0, 11.0, 600, O_LABEL, 0.95, "PERFORMANCE");
    y += 26.0;
    let fps = if s.fps > 0.0 { format!("{:.0}", s.fps) } else { "--".into() };
    let hero = y + 25.0;
    let hw = text(&mut c, k, PAD, hero, 46.0, 700, O_WHITE, 1.0, &fps);
    text(&mut c, k, PAD + hw + 7.0, hero + 10.0, 14.0, 600, O_LABEL, 1.0, "FPS");
    if s.frame_ms > 0.0 {
        text_right(&mut c, k, right, hero + 1.0, 20.0, 600, O_WHITE, 1.0, &format!("{:.1} ms", s.frame_ms));
    }
    if s.generation.0 > 1 {
        let shown = format!("{:.0} shown · FG {}x", s.screen_fps, s.generation.0);
        text_right(&mut c, k, right, hero + 21.0, 12.0, 600, O_CYAN, 1.0, &shown);
    }
    y += 55.0;

    // The last minute's lows, as rates.
    let rate_of = |ms: f32| if ms > 0.0 { format!("{:.0} fps", 1000.0 / ms) } else { "--".into() };
    let (one, tenth, longest) = match s.lows {
        Some([a, b, cc]) => (rate_of(a), rate_of(b), format!("{cc:.0} ms")),
        None => ("--".into(), "--".into(), "--".into()),
    };
    text(&mut c, k, PAD, y + 8.0, 12.5, 400, O_LABEL, 1.0, &format!("1% low {one}"));
    text(&mut c, k, PAD + 96.0, y + 8.0, 12.5, 400, O_LABEL, 1.0, &format!("0.1% low {tenth}"));
    text_right(&mut c, k, right, y + 8.0, 12.5, 400, O_LABEL, 1.0, &format!("longest {longest}"));
    y += 23.0;

    // The frames' times: one column a frame, the last 120, slow frames in salsa red.
    let graph_h = 46.0;
    let shown = s.frames.len().min(GRAPH_FRAMES);
    let recent = &s.frames[s.frames.len() - shown..];
    let top_ms = recent
        .iter()
        .copied()
        .fold(1000.0 / 30.0, f32::max)
        .max(s.lows.map_or(0.0, |l| l[2]))
        * 1.06;
    c.fill(PAD * k, y * k, INNER * k, graph_h * k, [20, 15, 12], 0.55);
    if !recent.is_empty() {
        let mut sorted = recent.to_vec();
        sorted.sort_by(f32::total_cmp);
        let median = sorted[sorted.len() / 2];
        let col_w = INNER / GRAPH_FRAMES as f32;
        let offset = GRAPH_FRAMES.saturating_sub(shown);
        for (i, &ms) in recent.iter().enumerate() {
            let bar_h = ((ms / top_ms).clamp(0.0, 1.0) * (graph_h - 5.0)).max(0.6);
            let x = PAD + (offset + i) as f32 * col_w;
            let colour = if ms > 1.5 * median { O_WARN } else { O_GOLD };
            c.fill(
                (x + col_w * 0.15) * k,
                (y + graph_h - bar_h) * k,
                (col_w * 0.7 * k).max(1.0),
                (bar_h * k).max(1.0),
                colour,
                0.95,
            );
        }
    }
    y += graph_h + 4.0;
    text(&mut c, k, PAD, y + 7.0, 10.5, 400, O_LABEL, 0.9, &format!("frame time · scale to {top_ms:.0} ms"));
    text_right(&mut c, k, right, y + 7.0, 10.5, 400, O_LABEL, 0.9, &format!("{shown} frames"));
    y += 22.0;

    // What holds the frame rate back, in plain words.
    if let Some(h) = &s.headline {
        let colour = if h.urgent { O_WARN } else { O_VALUE };
        let title = fit(&mut c, k, &h.title, 15.0, 600, INNER);
        text(&mut c, k, PAD, y + 10.0, 15.0, 600, colour, 1.0, &title);
        y += 22.0;
        if !h.detail.is_empty() {
            let detail = fit(&mut c, k, &h.detail, 11.5, 400, INNER);
            text(&mut c, k, PAD, y + 7.0, 11.5, 400, O_LABEL, 1.0, &detail);
            y += 21.0;
        }
    }

    // A label and its value with a bar under them.
    let meter = |c: &mut Canvas, y: &mut f32, label: &str, value: &str, fraction: Option<f32>, colour: [u8; 3]| {
        text(c, k, PAD, *y + 8.0, 12.5, 600, O_WHITE, 1.0, label);
        text_right(c, k, right, *y + 8.0, 12.5, 600, O_VALUE, 1.0, value);
        *y += 18.0;
        if let Some(f) = fraction {
            bar(c, k, PAD, *y, INNER, 5.0, f, colour);
            *y += 10.0;
        } else {
            *y += 2.0;
        }
    };

    // The card: how busy it is.
    if let Some(busy) = s.busy {
        let value = format!("{busy:.0}% busy");
        meter(&mut c, &mut y, "GPU", &value, Some(busy / 100.0), O_GOLD);
    }
    // Its memory: used against the target the layer aims under and the budget,
    // on a bar whose whole width is the budget, with the target marked on it.
    if let Some(v) = s.vram {
        if v.used > 0 || v.target > 0 || v.budget > 0 {
            let value = if v.target > 0 && v.budget > 0 && v.target != v.budget {
                format!("{:.1} / {:.1} / {:.1} GB", gb(v.used), gb(v.target), gb(v.budget))
            } else {
                format!("{:.1} / {:.1} GB", gb(v.used), gb(v.target.max(v.budget)))
            };
            let scale_to = v.budget.max(v.used).max(v.target).max(1);
            let limit = if v.target > 0 { v.target } else { v.budget };
            let colour = if limit > 0 && v.used > limit { O_WARN } else { O_GOLD };
            meter(&mut c, &mut y, "VRAM", &value, Some(v.used as f32 / scale_to as f32), colour);
            if v.target > 0 && v.budget > 0 {
                let mark = PAD + INNER * (v.target as f32 / scale_to as f32).clamp(0.0, 1.0);
                c.fill((mark - 0.75).max(PAD) * k, (y - 10.0) * k, 1.5 * k, 5.0 * k, O_WHITE, 0.9);
            }
        }
    }
    // The process's committed memory, and what a frame copies.
    if s.commit_bytes > 0 {
        meter(&mut c, &mut y, "RAM (committed)", &format!("{:.1} GB", gb(s.commit_bytes)), None, O_GOLD);
    }
    if let Some(copied) = s.copied_mb {
        meter(&mut c, &mut y, "Copied per frame", &format!("{copied:.0} MB"), None, O_GOLD);
    }
    // The host pipelines, as a quiet last line.
    let (ready, making, queued) = s.pipelines;
    if ready + making + queued > 0 {
        y += 4.0;
        text(&mut c, k, PAD, y + 7.0, 10.5, 400, O_LABEL, 0.9, &format!("Pipelines {ready} ready"));
        let note = if making + queued > 0 {
            format!("{making} building · {queued} queued")
        } else {
            "none compiling".to_owned()
        };
        let colour = if making + queued > 0 { O_VALUE } else { O_LABEL };
        text_right(&mut c, k, right, y + 7.0, 10.5, 400, colour, 0.95, &note);
        y += 18.0;
    }
    y += PAD;

    // Cut to the height it took.
    let used = ((y * k).ceil() as u32).clamp(1, c.h);
    let mut out = Canvas::new(c.w, used);
    out.k = k;
    for row in 0..used {
        let from = (row * c.w * 4) as usize;
        let to = (row * out.w * 4) as usize;
        out.px[to..to + (out.w * 4) as usize].copy_from_slice(&c.px[from..from + (out.w * 4) as usize]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::paint::{Headline, Vram};
    use super::*;

    fn sample() -> Snapshot {
        let frames: Vec<f32> = (0..120).map(|i| if i == 77 { 64.0 } else { 21.0 + (i % 7) as f32 * 0.8 }).collect();
        Snapshot {
            fps: 47.0,
            frame_ms: 21.3,
            low1_fps: 31.0,
            generation: (2, false),
            screen_fps: 94.0,
            counted: true,
            height: 1080,
            frames,
            lows: Some([32.0, 51.0, 64.0]),
            busy: Some(97.4),
            copied_mb: Some(212.0),
            commit_bytes: 9_400_000_000,
            vram: Some(Vram { used: 7_400_000_000, target: 8_800_000_000, budget: 10_200_000_000 }),
            pipelines: (12_345, 0, 0),
            headline: Some(Headline {
                title: "GPU is the limit".into(),
                detail: "97% busy — try a faster upscaling mode".into(),
                urgent: false,
            }),
        }
    }

    #[test]
    fn the_full_panel_paints_at_every_output_height_and_fits_its_width() {
        for height in [720u32, 1080, 1440, 2160, 1600] {
            let mut s = sample();
            s.height = height;
            let c = paint(&s);
            assert_eq!(c.px.len(), (c.w * c.h * 4) as usize, "height {height}");
            assert!(c.w > 0 && c.h > 0, "height {height}");
            assert!(c.px.chunks_exact(4).any(|p| p[3] > 0), "something was drawn");
            // Nothing is drawn on the last column only because fills are rounded inside.
            let k = scale(height) * super::super::super::panels::scale();
            assert!(c.w <= (W * k).ceil() as u32, "width {height}");
            assert!(c.h < (MAX_H * k) as u32, "the card is cut to its content ({height})");
        }
    }

    #[test]
    fn an_empty_snapshot_still_paints_a_short_card() {
        let mut s = sample();
        s.frames.clear();
        s.lows = None;
        s.busy = None;
        s.copied_mb = None;
        s.vram = None;
        s.commit_bytes = 0;
        s.pipelines = (0, 0, 0);
        s.headline = None;
        s.generation = (0, false);
        let sparse = paint(&s);
        let full = paint(&sample());
        assert!(sparse.h < full.h, "{} vs {}", sparse.h, full.h);
        assert!(sparse.h > 0);
    }

    #[test]
    fn more_than_120_frames_keep_the_last_120_and_the_same_card() {
        let mut s = sample();
        let mut frames: Vec<f32> = (0..300).map(|i| 14.0 + (i % 11) as f32).collect();
        frames[299] = 250.0; // the newest frame is slow: kept, in the graph and its scale
        s.frames = frames;
        let many = paint(&s);
        let mut s120 = s.clone();
        s120.frames = s.frames[s.frames.len() - 120..].to_vec();
        let exact = paint(&s120);
        assert_eq!((many.w, many.h), (exact.w, exact.h));
        assert_eq!(many.px, exact.px, "older frames than the last 120 change nothing");
    }

    #[test]
    fn an_urgent_headline_uses_the_warning_colour() {
        let mut s = sample();
        let calm = paint(&s);
        s.headline = Some(Headline { title: "VRAM over budget".into(), detail: "Lower the texture detail".into(), urgent: true });
        let urgent = paint(&s);
        let count = |c: &Canvas, rgb: [u8; 3]| {
            c.px.chunks_exact(4).filter(|p| p[0] == rgb[0] && p[1] == rgb[1] && p[2] == rgb[2]).count()
        };
        assert!(count(&urgent, O_WARN) > count(&calm, O_WARN) * 2);
    }

    /// Writes the full panel over a grey picture as a PPM in `LARP_FULL_PANEL_SHOT`
    /// (the file name gets the height), to look at.
    #[test]
    #[ignore = "writes a picture; run with LARP_FULL_PANEL_SHOT"]
    fn full_panel_picture() {
        let Some(dir) = std::env::var_os("LARP_FULL_PANEL_SHOT") else { return };
        for height in [1080u32, 2160] {
            for (name, urgent) in [("calm", false), ("urgent", true)] {
                let mut s = sample();
                s.height = height;
                if urgent {
                    s.headline = Some(Headline {
                        title: "VRAM over budget".into(),
                        detail: "Lower the texture detail or the stream budget".into(),
                        urgent: true,
                    });
                }
                let mut c = paint(&s);
                super::super::shade(&mut c.px, c.w, |_| 0.9);
                let shown = super::super::straight(&c.px);
                let w = c.w;
                let h = c.h;
                let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
                for p in shown {
                    ppm.extend_from_slice(&p[..3]);
                }
                std::fs::write(std::path::Path::new(&dir).join(format!("full-{name}-{height}.ppm")), ppm).unwrap();
            }
        }
    }
}
