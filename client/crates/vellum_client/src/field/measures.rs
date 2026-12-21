//! One game's measurements for the telemetry's `game_finished` event: frame-time and AI
//! decision-time percentiles, the gaps between frames reaching the display and the input lag
//! where the surface reports them, the late frames, the peak resident memory and the run's first
//! frame time. The app's feed collects them as the game plays ([`Measures`]) and builds a
//! [`GameMeasures`] when a view says the game is over.

use app_client::Input;
use serde::Serialize;
use vellum_host::timing::GpuTiming;
use vellum_host::{Reached, Ticked};
use vellum_session::SessionId;
use vellum_session::protocol::Status;
use vellum_telemetry::FrameBreakdown;

use crate::frame_log::FrameLog;

mod breakdown;
pub(crate) use breakdown::{FrameBreakdownTimes, GPU_HISTORY};

/// The width of one bucket of frame times, in nanoseconds: a tenth of a millisecond.
const BUCKET: u64 = 100_000;
/// How many buckets the frame times are counted in. The last holds every frame of 100 ms or
/// more. The frame log counts the waits for a drawable in buckets of the same shape.
const BUCKETS: usize = 1001;
/// A game of fewer frames than this has no frame-time percentiles: too few to mean anything.
const FEWEST_FRAMES: u64 = 10;

/// A stretch of frames shorter than this many seconds sends no `frames_summary`, so that a quick
/// look at the menus sends nothing.
pub const SUMMARY_AFTER_S: f64 = 30.0;

/// The median, 95th and 99th percentiles of a set of times, and the slowest, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Percentiles {
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

/// What one game measured. A number the game could not measure is `None`, never zero.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GameMeasures {
    /// The time each frame took, from its tick being handled to its frame finished, including
    /// any wait for a drawable. A percentile is the lower edge of its tenth-of-a-millisecond
    /// bucket. `None` for a game of fewer than ten frames.
    pub frame_ms: Option<Percentiles>,
    #[serde(flatten)]
    pub breakdown: FrameBreakdown,
    /// The frames that came late against the rate the host asked for (`FrameLog::is_late`).
    pub late_frames: u64,
    /// The time between two frames reaching the display, drawn one after the other
    /// (`Reached::gap`). Smooth motion is every gap one refresh long. `None` where the surface
    /// does not report presentations, or for fewer than ten frames.
    pub present_gap_ms: Option<Percentiles>,
    /// The time from an input's operating-system stamp to the display showing the first frame
    /// whose content changed after it (`Reached::latency`): how far a dragged card trails the
    /// cursor, or how long a click that acts on release took to show. `None`
    /// where the surface does not report presentations, or for fewer than ten such frames.
    pub input_lag_ms: Option<Percentiles>,
    /// The AI's thinking time per decision, with the animation throttle's time taken out, and
    /// its wall time from the decision opening to its answer (`vellum_session::ai::AgentMove`).
    /// `None` for a game in which the AI made no decision.
    pub ai_think_ms: Option<Percentiles>,
    pub ai_wall_ms: Option<Percentiles>,
    /// The most resident memory the process had used when the game ended, where the system
    /// says.
    pub peak_memory_bytes: Option<u64>,
    /// The time from the process start to its first presented frame, which every game of the
    /// run reports.
    pub first_frame_ms: Option<f64>,
}

/// What a stretch of frames that no `game_finished` covered measured, for `frames_summary`.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    /// `game` for a game that did not finish, `menus` for the frames drawn outside a game.
    pub screen: &'static str,
    pub frame_ms: Option<Percentiles>,
    pub breakdown: FrameBreakdown,
    pub late_frames: u64,
    pub present_gap_ms: Option<Percentiles>,
    pub peak_memory_bytes: Option<u64>,
    /// How long the stretch lasted.
    pub seconds: f64,
}

/// How long a run of frames lasted: the time between each frame and the one before it, where
/// no change of screen came between.
#[derive(Default)]
struct Stretch {
    ns: u64,
    previous: Option<u64>,
}

impl Stretch {
    fn frame(&mut self, tick: u64) {
        if let Some(previous) = self.previous {
            self.ns += tick.saturating_sub(previous);
        }
        self.previous = Some(tick);
    }

    fn seconds(&self) -> f64 {
        self.ns as f64 / 1e9
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Frame times counted in tenth-of-a-millisecond buckets. The buckets are made at the first
/// frame recorded, so that recording a frame after that allocates nothing.
#[derive(Default)]
pub struct FrameTimes(Option<Box<Histogram>>);

impl FrameTimes {
    fn prepare(&mut self) -> &mut Histogram {
        self.0.get_or_insert_default()
    }

    /// Counts a frame that took `ns` nanoseconds.
    pub fn record(&mut self, ns: u64) {
        self.prepare().record(ns);
    }

    /// Forgets every frame counted, keeping the buckets.
    pub fn reset(&mut self) {
        if let Some(histogram) = &mut self.0 {
            **histogram = Histogram::default();
        }
    }

    /// The percentiles of the frames counted, or `None` for fewer than ten.
    #[must_use]
    pub fn percentiles(&self) -> Option<Percentiles> {
        self.0.as_ref()?.percentiles(FEWEST_FRAMES)
    }
}

struct Histogram {
    counts: [u32; BUCKETS],
    frames: u64,
    slowest_ns: u64,
}

impl Default for Histogram {
    fn default() -> Self {
        Self {
            counts: [0; BUCKETS],
            frames: 0,
            slowest_ns: 0,
        }
    }
}

impl Histogram {
    fn record(&mut self, ns: u64) {
        let bucket = usize::try_from(ns / BUCKET).unwrap_or(usize::MAX);
        let count = &mut self.counts[bucket.min(BUCKETS - 1)];
        *count = count.saturating_add(1);
        self.frames += 1;
        self.slowest_ns = self.slowest_ns.max(ns);
    }

    fn percentiles(&self, fewest: u64) -> Option<Percentiles> {
        if self.frames < fewest {
            return None;
        }
        let at = |q: f64| {
            let rank = ((self.frames as f64 * q).ceil() as u64).max(1);
            let mut seen = 0;
            let bucket = self
                .counts
                .iter()
                .position(|&count| {
                    seen += u64::from(count);
                    seen >= rank
                })
                .unwrap_or(BUCKETS - 1);
            // Tenths of a millisecond, divided rather than multiplied so that 40 is 4.0 exactly.
            bucket as f64 / 10.0
        };
        Some(Percentiles {
            p50: at(0.5),
            p95: at(0.95),
            p99: at(0.99),
            max: self.slowest_ns as f64 / 1e6,
        })
    }
}

/// The nearest-rank percentiles of `times`, in milliseconds, or `None` when there are none.
/// Sorts `times`.
#[must_use]
pub fn percentiles_of(times: &mut [u64]) -> Option<Percentiles> {
    times.sort_unstable();
    let max = *times.last()?;
    let at = |q: f64| {
        let rank = ((times.len() as f64 * q).ceil() as usize).max(1);
        times[rank - 1] as f64
    };
    Some(Percentiles {
        p50: at(0.5),
        p95: at(0.95),
        p99: at(0.99),
        max: max as f64,
    })
}

/// What the game in progress has measured so far, and the measures of the last game that
/// ended.
#[derive(Default)]
pub struct Measures {
    /// The game the counts are for: the session of the latest view or AI decision.
    session: Option<SessionId>,
    frames: FrameTimes,
    breakdown: FrameBreakdownTimes,
    /// Recent GPU submissions and whether they drew a game. Completions arrive on later ticks.
    gpu_frames: [Option<(u64, bool)>; GPU_HISTORY],
    late_frames: u64,
    gaps: FrameTimes,
    lags: FrameTimes,
    /// Every AI decision's thinking and wall time, in milliseconds, kept whole however long
    /// the game, where the session keeps only its latest decisions.
    think_ms: Vec<u64>,
    wall_ms: Vec<u64>,
    first_frame_ms: Option<f64>,
    finished: Option<GameMeasures>,
    /// Whether a game is in progress: the latest view's status is a live one. Frames drawn
    /// while it is not are the menus' (`menus_frames`).
    in_game: bool,
    game_stretch: Stretch,
    menus_frames: FrameTimes,
    menus_breakdown: FrameBreakdownTimes,
    menus_late: u64,
    menus_gaps: FrameTimes,
    menus_stretch: Stretch,
    /// The summary of a game the player left before it ended, until it is taken.
    left: Option<Summary>,
}

impl Measures {
    /// Counts a frame the host drew: its time, from `Client::frame` through any wait for a
    /// drawable to its encoding and presenting, and whether it came late.
    pub fn frame(&mut self, ticked: &Ticked) {
        if self.frames.0.is_none() {
            self.frames.prepare();
            self.menus_frames.prepare();
            self.breakdown.prepare();
            self.menus_breakdown.prepare();
        }
        if let Some(sequence) = ticked.gpu_sequence {
            self.gpu_frames[sequence as usize % GPU_HISTORY] = Some((sequence, self.in_game));
        }
        let drawn = ticked.shown.map_or(0, |shown| shown.waited + shown.work());
        let late = u64::from(FrameLog::is_late(ticked));
        if self.in_game {
            self.frames.record(ticked.client + drawn);
            self.breakdown.frame(ticked);
            self.late_frames += late;
            self.game_stretch.frame(ticked.tick);
        } else {
            self.menus_frames.record(ticked.client + drawn);
            self.menus_breakdown.frame(ticked);
            self.menus_late += late;
            self.menus_stretch.frame(ticked.tick);
        }
    }

    /// Counts a completion for the game or menus that submitted it, if still being measured.
    pub fn gpu(&mut self, gpu: &GpuTiming) {
        let slot = &mut self.gpu_frames[gpu.sequence as usize % GPU_HISTORY];
        if let Some((sequence, in_game)) = *slot
            && sequence == gpu.sequence
        {
            *slot = None;
            if in_game {
                self.breakdown.gpu(gpu);
            } else {
                self.menus_breakdown.gpu(gpu);
            }
        }
    }

    fn clear_gpu_frames(&mut self, in_game: bool) {
        for slot in &mut self.gpu_frames {
            if slot.is_some_and(|(_, game)| game == in_game) {
                *slot = None;
            }
        }
    }

    /// Counts what the display did with a frame.
    pub fn presented(&mut self, reached: &Reached) {
        if let Some(gap) = reached.gap {
            if self.in_game {
                self.gaps.record(gap);
            } else {
                self.menus_gaps.record(gap);
            }
        }
        if let Some(latency) = reached.latency {
            self.lags.record(latency);
        }
    }

    /// Notes a view's session, starting the counts again for a new game, and keeps an AI
    /// decision's times.
    pub fn input(&mut self, input: &Input) {
        match input {
            Input::Update(update) => {
                self.game(update.session);
                let live = !matches!(
                    update.view.status,
                    Status::Over { .. } | Status::Stopped | Status::Idle
                );
                // A game that ends reports through `game_finished`, not a summary.
                if self.in_game && !live && !matches!(update.view.status, Status::Over { .. }) {
                    self.leave();
                }
                self.set_in_game(live);
            }
            Input::GameStopped(_) => {
                if self.in_game {
                    self.leave();
                }
                self.set_in_game(false);
            }
            Input::AiMove {
                session,
                think_ms,
                wall_ms,
            } => {
                self.game(*session);
                // The AI is deciding in a game, so the game is in progress.
                self.set_in_game(true);
                self.think_ms.push(*think_ms);
                self.wall_ms.push(*wall_ms);
            }
            _ => {}
        }
    }

    /// Starts the counts again when `session` is a game other than the one counted.
    fn game(&mut self, session: SessionId) {
        if self.session.replace(session) == Some(session) {
            return;
        }
        if self.in_game {
            // Another game began while this one was in progress: the player left it.
            self.leave();
        }
        self.clear_game();
    }

    /// Notes whether a game is in progress, which decides where the frames are counted.
    fn set_in_game(&mut self, in_game: bool) {
        if self.in_game != in_game {
            self.game_stretch.previous = None;
            self.menus_stretch.previous = None;
        }
        self.in_game = in_game;
    }

    /// The player left the game in progress before it ended: keeps its summary for
    /// [`Measures::take_left`] and starts its counts again.
    fn leave(&mut self) {
        self.left = self.summary("game", None);
        self.clear_game();
    }

    fn clear_game(&mut self) {
        self.frames.reset();
        self.breakdown.reset();
        self.clear_gpu_frames(true);
        self.late_frames = 0;
        self.gaps.reset();
        self.lags.reset();
        self.think_ms.clear();
        self.wall_ms.clear();
        self.game_stretch.clear();
    }

    /// The summary of a game the player left since this was last called, if it ran long enough.
    pub fn take_left(&mut self) -> Option<Summary> {
        self.left.take()
    }

    /// The frames of `screen` (`game` or `menus`) since the last `game_finished` or summary, or
    /// `None` when they lasted under [`SUMMARY_AFTER_S`]. The frames of a summary are not
    /// counted again. `peak_memory_bytes` is read from the system when `None`.
    pub fn summary(
        &mut self,
        screen: &'static str,
        peak_memory_bytes: Option<u64>,
    ) -> Option<Summary> {
        let game = screen == "game";
        let seconds = if game {
            &self.game_stretch
        } else {
            &self.menus_stretch
        }
        .seconds();
        if seconds < SUMMARY_AFTER_S {
            return None;
        }
        let peak = peak_memory_bytes.or_else(super::peak_memory_bytes);
        let summary = if game {
            Summary {
                screen,
                frame_ms: self.frames.percentiles(),
                breakdown: self.breakdown.summary(),
                late_frames: self.late_frames,
                present_gap_ms: self.gaps.percentiles(),
                peak_memory_bytes: peak,
                seconds,
            }
        } else {
            Summary {
                screen,
                frame_ms: self.menus_frames.percentiles(),
                breakdown: self.menus_breakdown.summary(),
                late_frames: self.menus_late,
                present_gap_ms: self.menus_gaps.percentiles(),
                peak_memory_bytes: peak,
                seconds,
            }
        };
        if game {
            self.frames.reset();
            self.breakdown.reset();
            self.clear_gpu_frames(true);
            self.late_frames = 0;
            self.gaps.reset();
            self.lags.reset();
            self.game_stretch.clear();
        } else {
            self.menus_frames.reset();
            self.menus_breakdown.reset();
            self.clear_gpu_frames(false);
            self.menus_late = 0;
            self.menus_gaps.reset();
            self.menus_stretch.clear();
        }
        Some(summary)
    }

    /// Notes the time from the process start to the first presented frame.
    pub fn first_frame(&mut self, ms: u64) {
        self.first_frame_ms = Some(ms as f64);
    }

    /// Builds the game's measures as it ends, with the peak memory `peak_memory_bytes` read,
    /// and keeps them for the `game_finished` event ([`Measures::finished`]).
    pub fn game_over(&mut self, peak_memory_bytes: Option<u64>) -> &GameMeasures {
        let measures = GameMeasures {
            frame_ms: self.frames.percentiles(),
            breakdown: self.breakdown.summary(),
            late_frames: self.late_frames,
            present_gap_ms: self.gaps.percentiles(),
            input_lag_ms: self.lags.percentiles(),
            ai_think_ms: percentiles_of(&mut self.think_ms),
            ai_wall_ms: percentiles_of(&mut self.wall_ms),
            peak_memory_bytes,
            first_frame_ms: self.first_frame_ms,
        };
        // These frames are `game_finished`'s now, and no summary covers them again.
        self.clear_game();
        self.finished.insert(measures)
    }

    /// The measures of the last game that ended, if one has.
    #[must_use]
    pub fn finished(&self) -> Option<&GameMeasures> {
        self.finished.as_ref()
    }
}

#[cfg(test)]
#[expect(
    clippy::float_cmp,
    reason = "each percentile is a whole number of milliseconds or of tenths, made exactly"
)]
mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use vellum_host::rate::Shown;

    /// The system allocator, counting the allocations this thread makes while `COUNTING` is
    /// set, as `vellum_inspect`'s `recorded_allocation` test does. Other tests of this crate
    /// never set it, so it counts nothing of theirs.
    struct Counting;

    thread_local! {
        static COUNTING: Cell<bool> = const { Cell::new(false) };
        static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    }

    fn count() {
        if COUNTING.with(Cell::get) {
            ALLOCATIONS.with(|n| n.set(n.get() + 1));
        }
    }

    #[expect(unsafe_code, reason = "a global allocator is an unsafe trait")]
    // SAFETY: every call is passed straight to the system allocator.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            count();
            // SAFETY: the caller upholds `alloc`'s contract, which is the system allocator's.
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            // SAFETY: `pointer` came from `alloc` above, so from the system allocator.
            unsafe { System.dealloc(pointer, layout) }
        }

        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            count();
            // SAFETY: as for `dealloc`, and the caller upholds `realloc`'s contract.
            unsafe { System.realloc(pointer, layout, size) }
        }
    }

    #[global_allocator]
    static GLOBAL: Counting = Counting;

    const MS: u64 = 1_000_000;

    /// A frame shown at 60 Hz whose client, wait and encoding took `ms` milliseconds in all,
    /// `since_last` after the frame before it.
    fn ticked(ms: u64, since_last: u64) -> Ticked {
        Ticked {
            tick: 0,
            clock: 0,
            since_last: Some(since_last),
            client: ms * MS / 2,
            shown: Some(Shown {
                waited: ms * MS / 4,
                encoded: ms * MS / 4,
                presented: 0,
            }),
            gpu_sequence: None,
            assets_idle: false,
            hz: 60.0,
            step: None,
        }
    }

    fn ai_move(session: u32, think_ms: u64, wall_ms: u64) -> Input {
        Input::AiMove {
            session: SessionId(session),
            think_ms,
            wall_ms,
        }
    }

    #[test]
    fn frame_percentiles_come_from_the_buckets() {
        let mut frames = FrameTimes::default();
        for _ in 0..100 {
            frames.record(4 * MS);
        }
        let all_four = frames.percentiles().unwrap();
        assert_eq!((all_four.p50, all_four.p99, all_four.max), (4.0, 4.0, 4.0));

        frames.reset();
        for _ in 0..99 {
            frames.record(4 * MS);
        }
        frames.record(50 * MS);
        let one_slow = frames.percentiles().unwrap();
        assert_eq!(one_slow.p50, 4.0);
        assert!(one_slow.p99 <= 50.0, "{one_slow:?}");
        assert_eq!(one_slow.max, 50.0);

        frames.reset();
        for _ in 0..9 {
            frames.record(4 * MS);
        }
        assert_eq!(frames.percentiles(), None, "nine frames are too few");
        frames.record(250 * MS);
        assert_eq!(
            frames.percentiles().unwrap().p99,
            100.0,
            "the overflow bucket"
        );
    }

    #[test]
    fn ai_percentiles_are_nearest_rank_of_the_sorted_times() {
        let mut times: Vec<u64> = (1..=100).rev().collect();
        let p = percentiles_of(&mut times).unwrap();
        assert_eq!((p.p50, p.p95, p.p99, p.max), (50.0, 95.0, 99.0, 100.0));
        assert_eq!(percentiles_of(&mut [7]).unwrap().p99, 7.0);
        assert_eq!(percentiles_of(&mut []), None);
    }

    #[test]
    fn a_scripted_game_measures_every_group() {
        let mut measures = Measures::default();
        measures.first_frame(850);
        measures.input(&ai_move(1, 900, 1500));
        // A frame 40 ms after the one before is late at 60 Hz.
        for gap in [16, 16, 40, 16, 16, 16, 16, 16, 16, 16, 16] {
            measures.frame(&ticked(4, gap * MS));
        }
        // A drag whose frames reached the display a refresh apart, one held for a second.
        for (gap, lag) in [(8, 20), (8, 21), (16, 30), (8, 20), (8, 20)] {
            for _ in 0..2 {
                measures.presented(&Reached {
                    at: 0,
                    gap: Some(gap * MS),
                    latency: Some(lag * MS),
                });
            }
        }
        measures.input(&ai_move(1, 100, 120));
        let game = measures.game_over(Some(1 << 30)).clone();
        let gaps = game.present_gap_ms.unwrap();
        assert_eq!((gaps.p50, gaps.max), (8.0, 16.0));
        let lag = game.input_lag_ms.unwrap();
        assert_eq!((lag.p50, lag.max), (20.0, 30.0));
        let frame = game.frame_ms.unwrap();
        assert_eq!((frame.p50, frame.max), (4.0, 4.0));
        assert_eq!(game.late_frames, 1);
        let think = game.ai_think_ms.unwrap();
        assert_eq!((think.p50, think.max), (100.0, 900.0));
        assert_eq!(game.ai_wall_ms.unwrap().max, 1500.0);
        assert_eq!(game.peak_memory_bytes, Some(1 << 30));
        assert_eq!(game.first_frame_ms, Some(850.0));
        assert_eq!(measures.finished(), Some(&game));
    }

    #[test]
    fn a_game_without_decisions_or_frames_leaves_those_groups_absent() {
        let mut measures = Measures::default();
        measures.input(&ai_move(1, 900, 1500));
        for _ in 0..20 {
            measures.frame(&ticked(4, 16 * MS));
        }
        // The next game's first decision starts the counts again.
        measures.input(&ai_move(2, 30, 40));
        measures.frame(&ticked(4, 16 * MS));
        let next = measures.game_over(None).clone();
        assert_eq!(next.frame_ms, None, "one frame is too few");
        assert_eq!((next.present_gap_ms, next.input_lag_ms), (None, None));
        assert_eq!(next.ai_think_ms.unwrap().max, 30.0);

        let mut quiet = Measures::default();
        quiet.set_in_game(true);
        for _ in 0..20 {
            quiet.frame(&ticked(4, 16 * MS));
        }
        let game = quiet.game_over(None);
        assert!(game.frame_ms.is_some());
        assert_eq!((game.ai_think_ms, game.ai_wall_ms), (None, None));
        assert_eq!((game.peak_memory_bytes, game.first_frame_ms), (None, None));
    }

    fn gpu(sequence: u64) -> GpuTiming {
        GpuTiming {
            sequence,
            submit_ns: 0,
            observed_ns: 0,
            main_pass_gpu_ns: Some(MS),
            main_pass_sampled: true,
            pass_gpu_ns: [Some(MS); vellum_render::GpuPass::COUNT],
            total_gpu_ns: Some(vellum_render::GpuPass::COUNT as u64 * MS),
        }
    }

    #[test]
    fn gpu_completions_follow_the_submitting_screen_and_expire_when_it_is_reported() {
        let mut measures = Measures::default();
        let frame = |sequence| Ticked {
            gpu_sequence: Some(sequence),
            tick: sequence * 31 * 1000 * MS,
            ..ticked(4, 16 * MS)
        };
        measures.frame(&frame(0));
        measures.frame(&frame(1));
        measures.set_in_game(true);
        measures.gpu(&gpu(0));
        measures.frame(&frame(2));
        measures.gpu(&gpu(2));

        let menus = measures.summary("menus", None).unwrap();
        assert_eq!(menus.breakdown.gpu_ms, Some([6.0; 3]));
        assert_eq!(
            menus.breakdown.gpu_passes_ms.unwrap()["panel_blur"],
            [1.0; 2]
        );
        assert_eq!(measures.game_over(None).breakdown.gpu_ms, Some([6.0; 3]));

        // This completion arrived after its menu stretch was reported.
        measures.gpu(&gpu(1));
        measures.set_in_game(false);
        measures.frame(&frame(3));
        measures.frame(&frame(4));
        let menus = measures.summary("menus", None).unwrap();
        assert_eq!(menus.breakdown.gpu_ms, None);
        assert_eq!(menus.breakdown.gpu_passes_ms, None);
    }

    #[test]
    fn recording_a_frame_allocates_nothing_after_the_first() {
        let mut measures = Measures::default();
        measures.frame(&ticked(4, 16 * MS));
        COUNTING.with(|c| c.set(true));
        for sequence in 0..2000 {
            measures.set_in_game(sequence % 2 == 0);
            measures.frame(&Ticked {
                gpu_sequence: Some(sequence),
                ..ticked(sequence % 300, 16 * MS)
            });
            // The first GPU result can arrive after any number of frames, and a pass can
            // appear for the first time after other passes have already been measured.
            let mut gpu = gpu(sequence);
            gpu.pass_gpu_ns[0] = (sequence > 10).then_some(MS);
            measures.gpu(&gpu);
        }
        COUNTING.with(|c| c.set(false));
        assert_eq!(ALLOCATIONS.with(Cell::get), 0);
    }
}
