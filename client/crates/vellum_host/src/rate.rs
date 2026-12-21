//! The frame rate a host asks the display for, and when it steps down or back up (decision C18
//! in docs/vellum-3d.md: the highest rate the display and device can hold, but smooth motion
//! comes first). Every host feeds this rule the time between its animating frames and carries
//! out the steps it returns: the macOS display link changes its preferred frame rate range, and
//! the phone hosts will change `CADisplayLink`'s and `Surface.setFrameRate`'s.
//!
//! A step down helps only when frames are late most of the time because drawing them does not
//! fit the interval: an even lower rate then beats an uneven higher one. It does not help a
//! tick that arrives late after a short frame, and on the development Mac's 120 Hz display a
//! lower rate adds late frames of its own.
//!
//! - **Settling.** The first `settle_frames` animating frames after the host opens are not
//!   counted: the first second of a new window was often late while the system set it up.
//! - **A frame misses the rate** when more than `late_intervals` of the chosen rate's
//!   intervals passed since the frame before it, while the ticks ran.
//! - **A miss is explained** when the frame before it spent more than `room` of the interval
//!   from the start of its tick to the return of its present call: the client's frame, the
//!   wait for a drawable, encoding and presenting. A slow GPU is explained, because its frames
//!   wait for a drawable. A tick that came late after a short frame is not.
//! - **A window server hold is not explained.** When the app's own work for the frame before
//!   had room and the GPU's last sampled main pass fit the interval, the wait for a drawable
//!   was the window server holding presentation to a lower cadence, not the app. macOS does
//!   this for a second or so at a time on a 120 Hz display, and asking for a lower rate then
//!   only keeps the app at that rate for `up_frames` after the hold has ended. The GPU gets
//!   the whole interval, not `room` of it, because it draws one frame while the CPU prepares
//!   the next: on a 120 Hz Apple laptop the main pass took about 4.7 ms at the median, over half
//!   of the 8.3 ms interval, while the app held 120 Hz. A host with no GPU samples counts every
//!   long wait as explained, so both desktop hosts sample the main pass where the device has
//!   timestamp queries (`winit_screen`, `native_surface::screen`).
//! - **Stepping down.** When `misses` of the last `window` animating frames were explained
//!   misses, the rule asks for the next rate that divides the display's (120 to 60 to 40 to
//!   30 Hz), down to `lowest_hz`. Before that it drops the Enhanced tier to Baseline, if the
//!   tier is chosen automatically and is Enhanced, but only when `misses` of those frames
//!   waited on the GPU: their own work had room, so the wait for a drawable made them late.
//!   The tier changes what the GPU draws, not the app's own work. A second of slow encoding,
//!   as when a screen first uploads many card images, therefore steps the rate down for a
//!   while instead of drawing Baseline for the rest of the session.
//! - **Stepping back up.** After a run of `up_frames` animating frames in which at most
//!   `up_misses` missed the rate or had work (the client's frame, encoding and presenting,
//!   without the wait for a drawable) over `room` of the higher rate's interval, it asks for
//!   the next rate up. More than `up_misses` such frames restart the run.
//! - **Not going back and forth.** When the rule steps down within `up_frames` frames of a
//!   step up, the step up failed, and the run the next one needs doubles, up to
//!   `up_frames_most`. A device whose window server cannot hold the higher rate therefore tries
//!   it less and less often instead of alternating. A single late frame after a step up is not
//!   a failure.
//! - **The player's limit.** The FPS Limit setting is a ceiling, `max_hz`: the rule never
//!   chooses a rate above it, and stepping up stops at it. The rule's rates are the display's
//!   rate divided by a whole number, so a limit that does not divide the display's rate holds
//!   the highest such rate below it (48 Hz on a 144 Hz display with a limit of 60). A limit at
//!   or above the display's rate holds the display's rate. The ceiling may be below
//!   `lowest_hz`, which only bounds the steps down.
//!
//! The thresholds are in `data/client/frame-rate.json`.

pub use kit_base::data::playback::FrameRate as Thresholds;
use kit_ui::input::Thermal;

/// What the rule needs to know of one animating frame, in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paced {
    /// The time since the frame before it, while the ticks ran.
    pub gap: u64,
    /// The app's own work for the frame: the client's frame, encoding its GPU commands and
    /// presenting, without the wait for a drawable.
    pub work: u64,
    /// The frame before it, from the start of its tick to the return of its present call:
    /// its work and its wait for a drawable. A miss counts toward a step down only when this
    /// is over `room` of the interval.
    pub previous: u64,
    /// The frame before it's own work, without its wait for a drawable.
    pub previous_work: u64,
    /// The GPU's most recent sampled time for the main render pass, if the host samples it.
    pub gpu: Option<u64>,
}

/// What drawing one frame cost, in nanoseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// Waiting for a drawable from the display: the window server's time, not the app's.
    pub waited: u64,
    /// Encoding the frame's GPU commands and submitting them, after the drawable came.
    pub encoded: u64,
    /// The present call, including what the host does just before it (`--slow-gpu` sleeps
    /// there). Zero for a host that does not measure it apart from encoding.
    pub presented: u64,
}

impl Shown {
    /// The app's own work for the frame: encoding and presenting, without the wait.
    #[must_use]
    pub fn work(&self) -> u64 {
        self.encoded + self.presented
    }
}

/// A change the host must make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Draw in the Baseline tier for the rest of the session (decision C8).
    Baseline,
    /// Ask the display for this rate, in frames a second.
    Rate(f32),
}

/// The rule's input and counters at a step, before they are reset for the new rate.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Decision {
    /// The frame that caused the step: its gap, its work and the frame before it.
    pub gap_ns: u64,
    pub work_ns: u64,
    pub previous_ns: u64,
    /// The frame before's own work and the last sampled GPU main pass (`Paced`).
    #[serde(default)]
    pub previous_work_ns: u64,
    #[serde(default)]
    pub gpu_ns: Option<u64>,
    /// Explained misses in the last `window` frames, and how many step down.
    pub missed: usize,
    pub window: usize,
    pub misses_needed: usize,
    pub late_intervals: f32,
    pub room_fraction: f32,
    /// The run toward a step up: its length, the frames in it that were late or lacked room,
    /// how many of those it may hold, and the length a step up needs.
    pub run: usize,
    pub run_bad: usize,
    pub up_misses: usize,
    pub run_needed: usize,
}

/// The rule's state: the rate chosen, and what the last frames did.
#[derive(Clone, Debug)]
pub struct RateRule {
    thresholds: Thresholds,
    display_hz: f32,
    /// The display's rate is divided by this to give the chosen rate.
    divisor: usize,
    /// The player's limit, in frames a second (`f32::INFINITY` for none).
    max_hz: f32,
    /// The smallest divisor whose rate is not above the player's limit (`max_hz`).
    least_divisor: usize,
    /// How many more frames are not counted while the window settles.
    settling: usize,
    /// Whether the tier may still drop to Baseline: it is Enhanced and chosen automatically.
    tier_can_drop: bool,
    thermal: Thermal,
    /// Each of the last `window` frames, as a ring: whether it was an explained miss, and
    /// whether that miss waited on the GPU (`Miss`). With how many were each.
    missed: Vec<Miss>,
    next: usize,
    missed_count: usize,
    gpu_count: usize,
    /// The run toward a step up, and the frames in it that were late or lacked room.
    run: usize,
    run_bad: usize,
    /// The run the next step up needs.
    up_frames: usize,
    /// Frames since the last step up, while a step down would still make it a failure.
    since_up: Option<usize>,
    decision: Option<Decision>,
}

impl RateRule {
    /// The rule for a display of `display_hz`, starting at the highest rate not above
    /// `max_hz`, the player's limit (`f32::INFINITY` for none). `tier_can_drop` says whether
    /// the tier is Enhanced and chosen automatically.
    #[must_use]
    pub fn new(display_hz: f32, max_hz: f32, tier_can_drop: bool, thresholds: Thresholds) -> Self {
        let least_divisor = least_divisor(display_hz, max_hz);
        Self {
            thresholds,
            display_hz,
            divisor: least_divisor,
            max_hz,
            least_divisor,
            settling: thresholds.settle_frames,
            tier_can_drop,
            thermal: Thermal::Nominal,
            missed: vec![Miss::None; thresholds.window.max(1)],
            next: 0,
            missed_count: 0,
            gpu_count: 0,
            run: 0,
            run_bad: 0,
            up_frames: thresholds.up_frames,
            since_up: None,
            decision: None,
        }
    }

    /// Allows or forbids the tier's drop from now on, after the player changed how the tier is
    /// chosen.
    pub fn set_tier_can_drop(&mut self, tier_can_drop: bool) {
        self.tier_can_drop = tier_can_drop;
    }

    /// Remember heat even under an explicit setting. Returning to Automatic while the
    /// device is still hot must not depend on another notification from the OS.
    pub(crate) fn set_thermal(&mut self, state: Thermal) {
        self.thermal = state;
    }

    /// Drops Automatic Enhanced once, without waiting for late frames or lowering the rate.
    pub(crate) fn thermal_drop(&mut self) -> bool {
        if !self.tier_can_drop || self.thermal < Thermal::Serious {
            return false;
        }
        self.tier_can_drop = false;
        self.decision = None;
        self.restart();
        true
    }

    /// Changes the player's limit to `max_hz`, and returns the rate to ask for if the chosen
    /// rate changes. A lower limit applies at once. A higher one applies at once only while the
    /// rule was held at the old limit; a rule that had stepped down for late frames steps back
    /// up as usual.
    pub fn set_limit(&mut self, max_hz: f32) -> Option<Step> {
        let least = least_divisor(self.display_hz, max_hz);
        let held = self.divisor == self.least_divisor;
        self.max_hz = max_hz;
        self.least_divisor = least;
        let divisor = if held || self.divisor < least {
            least
        } else {
            self.divisor
        };
        if divisor == self.divisor {
            return None;
        }
        self.divisor = divisor;
        self.since_up = None;
        self.restart();
        Some(Step::Rate(self.hz()))
    }

    /// Starts again for a display of `display_hz`, after the window moved to another display or
    /// the display's mode changed, and returns the rate to ask for, in frames a second. The rule goes back to the
    /// highest rate not above the player's limit, settles again, and forgets its late frames
    /// and failed step ups, which were measured on the old display. A rule that could not step
    /// below the display's rate (`FrameLoop::fixed_at`) still cannot.
    pub fn set_display_hz(&mut self, display_hz: f32) -> f32 {
        if self.thresholds.lowest_hz as f32 >= self.display_hz - 0.5 {
            self.thresholds.lowest_hz = display_hz.round() as usize;
        }
        self.display_hz = display_hz;
        self.least_divisor = least_divisor(display_hz, self.max_hz);
        self.divisor = self.least_divisor;
        self.settling = self.thresholds.settle_frames;
        self.up_frames = self.thresholds.up_frames;
        self.since_up = None;
        self.restart();
        self.hz()
    }

    /// The rate chosen, in frames a second.
    #[must_use]
    pub fn hz(&self) -> f32 {
        self.display_hz / self.divisor as f32
    }

    /// The display's rate, in frames a second: the most the rule asks for.
    #[must_use]
    pub fn display_hz(&self) -> f32 {
        self.display_hz
    }

    /// The chosen rate's interval, in nanoseconds.
    #[must_use]
    pub fn interval(&self) -> f64 {
        1e9 / f64::from(self.hz())
    }

    /// Whether a frame `gap` nanoseconds after the one before it missed the chosen rate.
    #[must_use]
    pub fn misses(&self, gap: u64) -> bool {
        gap as f64 > f64::from(self.thresholds.late_intervals) * self.interval()
    }

    /// Whether the frame before `paced` explains its miss, and how: it took over `room` of the
    /// interval from its tick to its present call, and either its own work lacked room
    /// (`Miss::Work`) or its own work had room and the GPU did not fit the interval
    /// (`Miss::Gpu`). With no GPU sample a long wait counts as the GPU's.
    fn explains(&self, paced: Paced) -> Miss {
        let interval = self.interval();
        let room = f64::from(self.thresholds.room) * interval;
        if paced.previous as f64 <= room {
            Miss::None
        } else if paced.previous_work as f64 > room {
            Miss::Work
        } else if paced.gpu.is_none_or(|gpu| gpu as f64 > interval) {
            Miss::Gpu
        } else {
            Miss::None
        }
    }

    /// Counts an animating frame, and returns the step the host must take, if any.
    pub fn frame(&mut self, paced: Paced) -> Option<Step> {
        if self.settling > 0 {
            self.settling -= 1;
            return None;
        }
        let missed = self.misses(paced.gap);
        let explained = if missed {
            self.explains(paced)
        } else {
            Miss::None
        };
        if let Some(since) = &mut self.since_up {
            *since += 1;
            if *since >= self.thresholds.up_frames {
                // The step up held: the next one needs only the ordinary run.
                self.up_frames = self.thresholds.up_frames;
                self.since_up = None;
            }
        }
        let old = std::mem::replace(&mut self.missed[self.next], explained);
        self.missed_count -= usize::from(old != Miss::None);
        self.gpu_count -= usize::from(old == Miss::Gpu);
        self.missed_count += usize::from(explained != Miss::None);
        self.gpu_count += usize::from(explained == Miss::Gpu);
        self.next = (self.next + 1) % self.missed.len();
        if self.missed_count >= self.thresholds.misses
            && let Some(step) = self.step_down(paced)
        {
            return Some(step);
        }
        if self.divisor <= self.least_divisor {
            return None;
        }
        self.run += 1;
        if missed || !self.has_room(paced.work) {
            self.run_bad += 1;
        }
        if self.run_bad > self.thresholds.up_misses {
            self.run = 0;
            self.run_bad = 0;
        } else if self.run >= self.up_frames {
            self.decision = Some(self.measurements(paced));
            self.divisor -= 1;
            self.restart();
            self.since_up = Some(0);
            return Some(Step::Rate(self.hz()));
        }
        None
    }

    /// The measurements for the most recent step, if there has been one.
    #[must_use]
    pub fn decision(&self) -> Option<Decision> {
        self.decision
    }

    fn measurements(&self, paced: Paced) -> Decision {
        Decision {
            gap_ns: paced.gap,
            work_ns: paced.work,
            previous_ns: paced.previous,
            previous_work_ns: paced.previous_work,
            gpu_ns: paced.gpu,
            missed: self.missed_count,
            window: self.missed.len(),
            misses_needed: self.thresholds.misses,
            late_intervals: self.thresholds.late_intervals,
            room_fraction: self.thresholds.room,
            run: self.run,
            run_bad: self.run_bad,
            up_misses: self.thresholds.up_misses,
            run_needed: self.up_frames,
        }
    }

    /// The tier, when enough misses waited on the GPU, or else the rate, one step lower; `None`
    /// at the lowest rate.
    fn step_down(&mut self, paced: Paced) -> Option<Step> {
        if self.tier_can_drop && self.gpu_count >= self.thresholds.misses {
            self.decision = Some(self.measurements(paced));
            self.tier_can_drop = false;
            self.restart();
            return Some(Step::Baseline);
        }
        let lower = self.display_hz / (self.divisor + 1) as f32;
        if lower < self.thresholds.lowest_hz as f32 - 0.5 {
            return None;
        }
        self.decision = Some(self.measurements(paced));
        if self.since_up.take().is_some() {
            // A step down soon after a step up: the step up failed, and the next one waits
            // twice as long.
            self.up_frames = (self.up_frames * 2).min(self.thresholds.up_frames_most);
        }
        self.divisor += 1;
        self.restart();
        Some(Step::Rate(self.hz()))
    }

    /// Whether a frame whose own work took `work` nanoseconds would fit the next rate up.
    fn has_room(&self, work: u64) -> bool {
        if self.divisor <= self.least_divisor {
            return false;
        }
        let higher = 1e9 * (self.divisor - 1) as f64 / f64::from(self.display_hz);
        work as f64 <= f64::from(self.thresholds.room) * higher
    }

    /// Forgets the frames before a step, which were shown at the old rate.
    fn restart(&mut self) {
        self.missed.fill(Miss::None);
        self.missed_count = 0;
        self.gpu_count = 0;
        self.run = 0;
        self.run_bad = 0;
    }
}

/// How the frame before a frame explains its miss (`RateRule::explains`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Miss {
    /// On time, or late for a reason a lower rate does not help.
    None,
    /// The app's own work lacked room.
    Work,
    /// The app's own work had room, and the frame waited on the GPU.
    Gpu,
}

/// The smallest whole number that divides `display_hz` to a rate not above `max_hz`. The
/// small allowance keeps a limit equal to a divisor's rate (60 on a 120 Hz display) at that
/// divisor despite rounding.
fn least_divisor(display_hz: f32, max_hz: f32) -> usize {
    let ratio = f64::from(display_hz) / f64::from(max_hz);
    ((ratio - 1e-3).ceil() as usize).max(1)
}

#[cfg(test)]
mod tests;
