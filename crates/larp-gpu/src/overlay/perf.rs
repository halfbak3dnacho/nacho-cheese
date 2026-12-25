//! The performance panel, in a corner of the output, painted by [`super::painted`] (F9,
//! `larp_hle`'s gameinput, goes through its sizes): small (one line: the rate, the frame time and
//! the 1 % low) and full (a card: the rate as the headline, the last 120 frames' graph, the last
//! minute's lows, what holds the frame rate back in plain words, and the meters that matter —
//! GPU, VRAM against its target and budget, committed RAM, copies a frame, pipelines) and off.
//! Shown from the start with `LARP_PERF_OVERLAY` (`mini`, or `1` or `medium`). The settings menu,
//! in the middle, shows beside it.
//!
//! Hidden, a present reads one atomic here (and, at most every 50 ms, F9: [`poll_key`]). Shown,
//! each of the title's frames at the host's present notes its time ([`frame`]), and four times a
//! second the full panel's figures are taken from counts kept elsewhere (atomics, the frame
//! line's per-second figures ([`second`]) and the system's memory queries; no lock of the
//! submission path is taken) and sent to its painting thread.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

/// The panel's size: off, small or medium.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Off = 0,
    Small = 1,
    Medium = 2,
}

impl Size {
    pub fn of(n: u32) -> Size {
        match n % 3 {
            1 => Size::Small,
            2 => Size::Medium,
            _ => Size::Off,
        }
    }
}

/// Presses of F9 so far (the size is this modulo 3, [`Size::of`]), with the environment's start
/// size; [`UNREAD`] until the environment was read.
static TOGGLES: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

/// [`TOGGLES`], read from the environment the first time.
fn toggles() -> u32 {
    let t = TOGGLES.load(Ordering::Acquire);
    if t != UNREAD {
        return t;
    }
    let start = match std::env::var("LARP_PERF_OVERLAY").unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => Size::Off,
        "mini" | "small" => Size::Small,
        _ => Size::Medium,
    };
    let _ = TOGGLES.compare_exchange(UNREAD, start as u32, Ordering::AcqRel, Ordering::Acquire);
    TOGGLES.load(Ordering::Acquire)
}

/// The panel's size now.
pub fn size() -> Size {
    Size::of(toggles())
}

/// Whether F9 is held, as last seen.
static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F9 seen held or not (by the title's input or by [`poll_key`]): a press shows the next size.
pub fn key(held: bool) {
    if HELD.swap(held, Ordering::AcqRel) != held && held {
        toggle();
    }
}

/// F9 read while the game's window has the focus, at most every [`POLL_EVERY_MS`]: the title does not
/// poll its input at every moment (at the start, while it loads), and a press then was lost. (A
/// press is held for longer than that, and the queries are system calls: not made at each present.)
fn poll_key() {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1;
    let last = LAST.load(Ordering::Relaxed);
    if last != 0 && now - last < POLL_EVERY_MS {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: plain queries of the foreground window and the key's state.
    let ours = unsafe {
        let window = GetForegroundWindow();
        !window.is_invalid() && GetWindowThreadProcessId(window, Some(&mut pid)) != 0 && pid == std::process::id()
    };
    if ours {
        // SAFETY: as above.
        key(unsafe { GetAsyncKeyState(0x78) } as u16 & 0x8000 != 0);
    }
}

/// The time between two readings of F9 by [`poll_key`].
const POLL_EVERY_MS: u64 = 50;

/// The next size: small, medium, off, and small again.
pub fn toggle() {
    toggles();
    // Under the sampler's lock, so that a panel being made as it is hidden
    // is not shown after.
    let mut sampler = sampler::lock();
    let now = Size::of(TOGGLES.fetch_add(1, Ordering::AcqRel).wrapping_add(1));
    if now != Size::Medium {
        // Left the full card: let its sampler, its painting thread and its
        // history go; it starts anew when the full card is shown again.
        *sampler = None;
    }
    drop(sampler);
    super::painted::sized(now);
}

/// Shows the panel at `size` from now on (the settings menu): as F9 would after enough presses.
pub fn set_size(size: Size) {
    let t = toggles();
    let mut sampler = sampler::lock();
    let ahead = (size as u32 + 3 - t % 3) % 3;
    if ahead == 0 {
        return;
    }
    TOGGLES.store(t + ahead, Ordering::Release);
    if size != Size::Medium {
        *sampler = None;
    }
    drop(sampler);
    super::painted::sized(size);
}

/// Sessions of the panel so far: one more each time it shows after being off, so that its history
/// starts anew then but not from size to size.
fn session(t: u32) -> u32 {
    // Each round of three presses is one session; the start size counts as the first round's.
    t / 3
}

/// Frame generation now: frames shown for each of the title's (0: off), its name, whether it is
/// AMD's (one added to each), and whether Streamline presents the generated frames (our presents
/// then count only the title's).
pub(super) fn generation() -> (u32, &'static str, bool, bool) {
    if crate::slfg::live() {
        let n = crate::slfg::shown_per_frame();
        return if n > 1 { (n, "DLSS", false, true) } else { (0, "", false, true) };
    }
    match crate::dlssfg::running() {
        Some(g) => (
            crate::dlssfg::generated_each() + 1,
            g.name(),
            matches!(g, crate::dlssfg::Generator::Fsr | crate::dlssfg::Generator::Ditto),
            false,
        ),
        None => (0, "", false, false),
    }
}

/// Swap chain presents so far, on either path (the title's frames, and
/// frame generation's own with them).
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// A swap chain present was made.
pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
    benchmark_present();
}

/// A finished benchmark's numbers: presented frame intervals over the requested seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchmarkResult {
    /// Seconds the run actually lasted (first present to the finishing present).
    pub seconds: f32,
    /// Frame intervals recorded (presented frames after the first).
    pub frames: u32,
    /// Mean frame rate of the recorded intervals (`1000 / ms_mean`).
    pub fps_mean: f32,
    pub ms_mean: f32,
    pub ms_median: f32,
    /// Mean of the slowest 1 % of intervals, None under 100 frames.
    pub ms_1pct_low: Option<f32>,
    /// Mean of the slowest 0.1 % of intervals, None under 100 frames.
    pub ms_0p1pct_low: Option<f32>,
    /// Longest interval.
    pub ms_max: f32,
}

struct Bench {
    id: u64,
    duration_s: f32,
    started: Instant,
    last: Option<Instant>,
    times: Vec<f32>,
}

static BENCH: std::sync::Mutex<Option<Bench>> = std::sync::Mutex::new(None);
static BENCH_DONE: std::sync::Mutex<Option<(u64, BenchmarkResult)>> = std::sync::Mutex::new(None);
static BENCH_SEQ: AtomicU64 = AtomicU64::new(0);
static BENCH_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Starts a benchmark over the next `seconds` (1 to 120) of presented frames. Its result is
/// published by [`benchmark_last`] when it finishes; starting another replaces the run.
pub fn benchmark_start(seconds: f32) {
    let seconds = if seconds.is_finite() { seconds.clamp(1.0, 120.0) } else { 10.0 };
    let id = BENCH_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
    if let Ok(mut slot) = BENCH.lock() {
        *slot = Some(Bench {
            id,
            duration_s: seconds,
            started: Instant::now(),
            last: None,
            times: Vec::with_capacity((seconds * 120.0) as usize),
        });
        BENCH_ACTIVE.store(true, Ordering::Release);
    }
}

/// The running benchmark's progress: `(elapsed seconds, duration seconds)`, None when idle.
pub fn benchmark_running() -> Option<(f32, f32)> {
    if !BENCH_ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    let slot = BENCH.lock().ok()?;
    let run = slot.as_ref()?;
    Some((
        run.started.elapsed().as_secs_f32().min(run.duration_s),
        run.duration_s,
    ))
}

/// The last finished benchmark: its id (increases with every start) and numbers.
pub fn benchmark_last() -> Option<(u64, BenchmarkResult)> {
    BENCH_DONE.lock().ok().and_then(|done| *done)
}

fn bench_result(seconds: f32, times: &[f32]) -> BenchmarkResult {
    let frames = times.len();
    if frames == 0 {
        return BenchmarkResult {
            seconds,
            frames: 0,
            fps_mean: 0.0,
            ms_mean: 0.0,
            ms_median: 0.0,
            ms_1pct_low: None,
            ms_0p1pct_low: None,
            ms_max: 0.0,
        };
    }
    let sum: f32 = times.iter().sum();
    let mean = sum / frames as f32;
    let mut sorted = times.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let median = if frames % 2 == 1 {
        sorted[frames / 2]
    } else {
        (sorted[frames / 2 - 1] + sorted[frames / 2]) * 0.5
    };
    let lows = frame_lows(times.iter().copied());
    BenchmarkResult {
        seconds,
        frames: frames as u32,
        fps_mean: if mean > 0.0 { 1000.0 / mean } else { 0.0 },
        ms_mean: mean,
        ms_median: median,
        ms_1pct_low: lows.map(|l| l[0]),
        ms_0p1pct_low: lows.map(|l| l[1]),
        ms_max: sorted[frames - 1],
    }
}

fn benchmark_present() {
    if !BENCH_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    let Ok(mut slot) = BENCH.lock() else {
        return;
    };
    let Some(run) = slot.as_mut() else {
        BENCH_ACTIVE.store(false, Ordering::Release);
        return;
    };
    let now = Instant::now();
    if let Some(last) = run.last {
        let ms = now.duration_since(last).as_secs_f32() * 1000.0;
        if ms.is_finite() && ms >= 0.0 {
            run.times.push(ms);
        }
    }
    run.last = Some(now);
    let elapsed = now.duration_since(run.started).as_secs_f32();
    if elapsed >= run.duration_s {
        let id = run.id;
        let times = std::mem::take(&mut run.times);
        let result = bench_result(elapsed, &times);
        *slot = None;
        BENCH_ACTIVE.store(false, Ordering::Release);
        if let Ok(mut done) = BENCH_DONE.lock() {
            *done = Some((id, result));
        }
    }
}

/// The frame line's figures of its last second, as f32 bits (NaN before
/// the first): the card's busy share in percent (NaN too while it is not
/// known), and the megabytes of title memory a frame copied.
static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

/// The frame line's figures of the second just counted (`host`'s meter).
pub(crate) fn second(busy_percent: Option<f64>, copied_mb: f64) {
    BUSY.store(
        (busy_percent.unwrap_or(f64::NAN) as f32).to_bits(),
        Ordering::Relaxed,
    );
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

pub(crate) use sampler::frame;

/// Frame times (ms) for the 1% low, 0.1% low, and longest frame. Both F9
/// panels use the mean duration of the slowest fraction of title frames.
pub(super) fn frame_lows(times: impl ExactSizeIterator<Item = f32>) -> Option<[f32; 3]> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<_> = times.collect();
    let one = count.div_ceil(100);
    let tenth = count.div_ceil(1000);
    let descending = |a: &f32, b: &f32| b.total_cmp(a);
    samples.select_nth_unstable_by(one - 1, descending);
    let tail = &mut samples[..one];
    tail.sort_unstable_by(descending);
    Some([tail.iter().sum::<f32>() / one as f32, tail[..tenth].iter().sum::<f32>() / tenth as f32, tail[0]])
}

#[cfg(test)]
#[test]
fn bench_result_computes_rate_median_and_lows() {
    let times: Vec<f32> = (1..=200).map(|i| i as f32).collect();
    let r = bench_result(2.0, &times);
    assert_eq!(r.frames, 200);
    assert!((r.ms_mean - 100.5).abs() < 1e-4);
    assert!((r.fps_mean - 1000.0 / 100.5).abs() < 1e-4);
    assert!((r.ms_median - 100.5).abs() < 1e-4);
    assert!((r.ms_1pct_low.unwrap() - 199.5).abs() < 1e-4);
    assert!((r.ms_0p1pct_low.unwrap() - 200.0).abs() < 1e-4);
    assert_eq!(r.ms_max, 200.0);
    let empty = bench_result(1.0, &[]);
    assert_eq!((empty.frames, empty.fps_mean, empty.ms_1pct_low), (0, 0.0, None));
}

#[cfg(test)]
#[test]
fn frame_lows_match_the_sorted_tail_across_cutoffs_and_ties() {
    for n in [0usize, 99, 100, 101, 200, 999, 1000, 1001, 3600] {
        let mut times: Vec<_> = (0..n).map(|i| (i * 37 % 53 + 5) as f32).collect();
        let got = frame_lows(times.iter().copied());
        if n < 100 {
            assert_eq!(got, None);
            continue;
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let mean = |k: usize| times[..k].iter().sum::<f32>() / k as f32;
        assert_eq!(got, Some([mean(n.div_ceil(100)), mean(n.div_ceil(1000)), times[0]]));
    }
}

mod sampler {
    use std::collections::VecDeque;
    use std::sync::mpsc::Sender;
    use std::sync::{Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    use super::super::painted::paint::{Headline, Snapshot, Vram};
    use super::{BUSY, COPIED, Ordering, PRESENTS, Size, TOGGLES, session, toggles};

    /// The frames the graph shows.
    const GRAPH_FRAMES: usize = 120;
    /// How often the panel is made anew.
    const REFRESH: Duration = Duration::from_millis(250);
    /// The frames the rate and the time are of: the last second's.
    const RATE_OVER_MS: f32 = 1000.0;
    /// The frames the lows and the longest frame are of: the last minute's.
    const LOWS_OVER_MS: f32 = 60_000.0;
    /// The samples of the presents' count the shown rate is over (the last second's, at [`REFRESH`]).
    const PRESENT_SAMPLES: usize = 5;

    /// What the full panel is made from, kept while it shows.
    pub(super) struct Sampler {
        /// The [`session`] it was started in: shown again, it starts anew.
        session: u32,
        last: Instant,
        /// The last frames' times, milliseconds, oldest first.
        times: VecDeque<f32>,
        /// The times of the last [`LOWS_OVER_MS`] of frames, oldest first, and their sum.
        minute: VecDeque<f32>,
        minute_ms: f32,
        refreshed: Option<Instant>,
        /// The presents' count at the last refreshes, oldest first.
        presents: VecDeque<(Instant, u64)>,
        /// The painting thread the snapshots go to (`painted::full_painter`).
        to_paint: Sender<Snapshot>,
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One of the title's frames reached the host's present (on either path).
    pub(crate) fn frame() {
        super::poll_key();
        let size = Size::of(toggles());
        if size == Size::Off {
            return;
        }
        if size == Size::Small {
            // (The small panel is painted: its record is `painted`'s.)
            super::super::painted::frame(PRESENTS.load(Ordering::Relaxed));
            return;
        }
        let mut held = lock();
        let t = TOGGLES.load(Ordering::Acquire);
        if Size::of(t) != Size::Medium {
            return;
        }
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.session != session(t)) {
            *held = Some(Sampler {
                session: session(t),
                last: now,
                times: VecDeque::with_capacity(GRAPH_FRAMES + 1),
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
                to_paint: super::super::painted::full_painter(),
            });
        }
        let s = held.as_mut().expect("made above");
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.times.push_back(ms);
            while s.times.len() > GRAPH_FRAMES {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            while s.minute.len() > 1 && s.minute_ms - s.minute[0] >= LOWS_OVER_MS {
                s.minute_ms -= s.minute.pop_front().unwrap_or(0.0);
            }
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        let snapshot = s.snapshot();
        let _ = s.to_paint.send(snapshot);
    }

    fn gb(bytes: u64) -> f64 {
        bytes as f64 / f64::from(1u32 << 30)
    }

    /// What holds the frame rate back, in plain words, from what is known now.
    fn headline(busy: Option<f32>, vram: Option<Vram>, pipelines: (u64, u64, u64), fps: f64) -> Option<Headline> {
        if let Some(v) = vram {
            if v.budget > 0 && v.used > v.budget {
                return Some(Headline {
                    title: "VRAM over budget".into(),
                    detail: "Lower the texture detail or the stream budget".into(),
                    urgent: true,
                });
            }
            let limit = if v.target > 0 { v.target } else { v.budget };
            if limit > 0 && v.used > limit {
                return Some(Headline {
                    title: "VRAM over its target".into(),
                    detail: format!("{:.1} of {:.1} GB used — lower texture detail", gb(v.used), gb(limit)),
                    urgent: true,
                });
            }
        }
        let (_, making, queued) = pipelines;
        if making + queued > 0 {
            return Some(Headline {
                title: "Compiling pipelines".into(),
                detail: format!("{making} building, {queued} queued"),
                urgent: false,
            });
        }
        // Nothing counts yet: no verdict.
        if fps <= 0.0 {
            return None;
        }
        let busy = busy?;
        if busy >= 85.0 {
            Some(Headline {
                title: "GPU is the limit".into(),
                detail: format!("{busy:.0}% busy — try a faster upscaling mode"),
                urgent: false,
            })
        } else if busy <= 60.0 {
            Some(Headline {
                title: "CPU is the limit".into(),
                detail: format!("GPU {busy:.0}% busy — waits on the processor"),
                urgent: false,
            })
        } else {
            Some(Headline {
                title: "Balanced".into(),
                detail: format!("GPU {busy:.0}% busy"),
                urgent: false,
            })
        }
    }

    impl Sampler {
        fn snapshot(&self) -> Snapshot {
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.times.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            let fps = if n > 0 { f64::from(n) * 1000.0 / f64::from(sum) } else { 0.0 };
            let lows = super::frame_lows(self.minute.iter().copied());
            let (each, _, amd, streamline) = super::generation();
            let shown = if streamline {
                (each > 1 && n > 0).then(|| fps * f64::from(each))
            } else {
                match (self.presents.front(), self.presents.back()) {
                    (Some(&(t0, c0)), Some(&(t1, c1))) if each > 0 && t1 > t0 => {
                        Some((c1 - c0) as f64 / t1.duration_since(t0).as_secs_f64())
                    }
                    _ => None,
                }
            };
            let read = |v: &std::sync::atomic::AtomicU32| f32::from_bits(v.load(Ordering::Relaxed));
            let (busy_bits, copied_bits) = (read(&BUSY), read(&COPIED));
            let busy = (!busy_bits.is_nan()).then_some(busy_bits);
            let copied_mb = (!copied_bits.is_nan()).then_some(copied_bits);
            let vram = crate::host::host().and_then(|h| h.video_memory_groups()).map(|g| {
                let target = crate::cardmem::figures().map_or(g[0][0], |f| f.target());
                Vram {
                    used: g[0][1],
                    target,
                    budget: g[0][0],
                }
            });
            let [made, loaded, making, waiting] = crate::pipeline::host_counts();
            let pipelines = (made + loaded, making, waiting.saturating_sub(making));
            let frames: Vec<f32> = self.times.iter().copied().collect();
            let limit = headline(busy, vram, pipelines, fps);
            Snapshot {
                fps,
                frame_ms: if n > 0 { f64::from(sum) / f64::from(n) } else { 0.0 },
                low1_fps: lows.map_or(0.0, |[ms, _, _]| if ms > 0.0 { 1000.0 / f64::from(ms) } else { 0.0 }),
                generation: (each, amd),
                screen_fps: if each > 1 { shown.unwrap_or(fps) } else { fps },
                counted: lows.is_some(),
                // The painter takes the output's height from `painted`'s output size.
                height: 0,
                frames,
                lows,
                busy,
                copied_mb,
                commit_bytes: crate::host::private_bytes(),
                vram,
                pipelines,
                headline: limit,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn vram(used_gb: f64, target_gb: f64, budget_gb: f64) -> Option<Vram> {
            Some(Vram {
                used: (used_gb * f64::from(1u32 << 30)) as u64,
                target: (target_gb * f64::from(1u32 << 30)) as u64,
                budget: (budget_gb * f64::from(1u32 << 30)) as u64,
            })
        }

        #[test]
        fn headline_prefers_memory_then_compiling_then_the_card_or_the_processor() {
            // Over budget: urgent, ahead of anything else.
            let h = headline(Some(50.0), vram(8.6, 8.0, 8.5), (100, 0, 0), 60.0).expect("headline");
            assert!(h.urgent && h.title.contains("budget"), "{h:?}");
            // Over target: urgent.
            let h = headline(Some(99.0), vram(7.4, 7.0, 8.5), (100, 0, 0), 60.0).expect("headline");
            assert!(h.urgent && h.title.contains("target"), "{h:?}");
            // Within target: compiling pipelines is named before the limiter.
            let h = headline(Some(99.0), vram(5.0, 7.0, 8.5), (100, 2, 3), 60.0).expect("headline");
            assert!(!h.urgent && h.title.contains("Compiling") && h.detail.contains("2 building, 3 queued"), "{h:?}");
            // GPU-bound, CPU-bound, balanced; nothing known: none.
            for (busy, fps, want) in [(Some(97.0), 25.0, "GPU is the limit"), (Some(40.0), 60.0, "CPU is the limit"), (Some(72.0), 60.0, "Balanced")] {
                let h = headline(busy, None, (100, 0, 0), fps).expect("headline");
                assert!(!h.urgent && h.title == want, "{busy:?} -> {h:?}");
            }
            assert!(headline(None, None, (100, 0, 0), 60.0).is_none());
            // No frames yet: the card states no verdict, however idle the GPU is.
            assert!(headline(Some(30.0), None, (0, 0, 0), 0.0).is_none());
            assert!(headline(Some(97.0), None, (0, 0, 0), 0.0).is_none());
        }
    }
}

/// Shows the full panel's painted picture in the corner, if the full panel is still the size
/// shown (under the sampler's lock, which a change of size takes).
pub(super) fn show_full(painter: super::Painter) {
    let _held = sampler::lock();
    if size() == Size::Medium {
        super::show_painted_in_corner(painter);
    }
}
