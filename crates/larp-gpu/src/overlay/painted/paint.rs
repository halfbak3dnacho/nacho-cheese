// Ported from the author's own panels for VIctory and Darner (their `hud.rs`): the palette.
//! What a painted panel is drawn from: the figures of the moment ([`Snapshot`]) and the palette.

/// The card's memory: in use, the target the layer aims to stay under, and the budget.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Vram {
    pub(crate) used: u64,
    pub(crate) target: u64,
    pub(crate) budget: u64,
}

/// What holds the frame rate back, in plain words.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Headline {
    pub(crate) title: String,
    pub(crate) detail: String,
    /// A problem (memory), shown in the warning colour.
    pub(crate) urgent: bool,
}

/// The figures a painted panel is drawn from, taken every half second.
#[derive(Clone, Default)]
pub(crate) struct Snapshot {
    /// The title's frame rate, its frame time and the 1 % low's rate.
    pub(crate) fps: f64,
    pub(crate) frame_ms: f64,
    pub(crate) low1_fps: f64,
    /// Frame generation: frames shown for each of the title's (0: off), and whether it is AMD's.
    pub(crate) generation: (u32, bool),
    /// The frames a second the screen shows (generated ones included).
    pub(crate) screen_fps: f64,
    /// Whether any frame counts yet (until then the figures show "--").
    pub(crate) counted: bool,
    pub(crate) height: u32,
    /// The last frames' times (ms), oldest first, for the full panel's graph.
    pub(crate) frames: Vec<f32>,
    /// The last minute's slowest frames: 1 %, 0.1 % low and longest (ms).
    pub(crate) lows: Option<[f32; 3]>,
    /// How busy the card is (percent) and the megabytes a frame copies.
    pub(crate) busy: Option<f32>,
    pub(crate) copied_mb: Option<f32>,
    /// The process's committed private memory, in bytes.
    pub(crate) commit_bytes: u64,
    pub(crate) vram: Option<Vram>,
    /// Host pipelines ready, being built and queued.
    pub(crate) pipelines: (u64, u64, u64),
    /// What holds the frame rate back, if anything is known.
    pub(crate) headline: Option<Headline>,
}

// Palette (sRGB 0..255): Nacho Sol, the settings menu's (charred night, warm
// cream, queso gold, salsa red, jalapeño green, muted olive).
pub(crate) const O_WHITE: [u8; 3] = [255, 243, 220];
pub(crate) const O_LABEL: [u8; 3] = [199, 182, 154];
pub(crate) const O_CYAN: [u8; 3] = [123, 218, 133];
pub(crate) const O_GOLD: [u8; 3] = [246, 181, 60];
pub(crate) const O_VALUE: [u8; 3] = [255, 214, 143];
pub(crate) const O_WARN: [u8; 3] = [255, 122, 110];
