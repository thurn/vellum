//! When the frames the loop drew reached the display, where the surface reports it
//! (`vellum_render::Presentation`), and how old the newest input each one answered was by then.
//!
//! A frame counter fed by submissions can read 120 while a dragged card lags the cursor or moves
//! in uneven steps: the window server may hold a drawable for a refresh or skip it, and a frame
//! submitted on time can still show a pointer position read long before. The gap between two
//! frames reaching the display measures the steps, and the time from an input's operating-system
//! stamp to the display showing the first frame whose drawn content differs from the frame before
//! it measures the lag. A button acts on the release of a click, so the first frame after the
//! press can look the same as the one before it, and the response comes frames later.

use std::collections::VecDeque;
use std::hash::Hasher;
use std::time::{Duration, Instant};

use vellum_render::Presentation;

use crate::performance::Samples;

use super::{Draw, FrameLoop, Ticks};

/// The most frames kept waiting for their presentation. Metal reports each within a few
/// refreshes, so more than this means the reports for the oldest never came.
const WAITING: usize = 16;

/// How long an input that no changed frame has answered stays the one a lag is measured from.
/// A press that acts on its release is answered within this. Past it, the input is one after
/// which nothing changed (a pointer moving over the empty table), and the next input replaces
/// it, so that a later click is not timed from it.
const UNANSWERED: Duration = Duration::from_millis(500);

/// What the display did with one frame the loop drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    /// When the frame appeared, in nanoseconds since the client started.
    pub at: u64,
    /// The time since the frame before it appeared, when the loop drew the two one after the
    /// other without its ticks stopping in between. A skipped frame between them lengthens it.
    pub gap: Option<u64>,
    /// The time from the operating system's stamp on the oldest input that no frame had
    /// answered, to this frame appearing, when this is the first frame whose content differs
    /// from the one before it. `None` for any other frame.
    pub latency: Option<u64>,
}

/// The frames waiting for their presentation and the input the next one will answer.
#[derive(Default)]
pub(super) struct Presents {
    waiting: VecDeque<Waiting>,
    /// When the last frame appeared.
    last: Option<Instant>,
    /// The oldest stamp on an input that no frame with changed content has answered yet.
    input: Option<Instant>,
    /// The content of the frame drawn last (`content`), to tell whether the next one differs.
    content: Option<u64>,
    /// Reused for each batch of presentations, so that taking them allocates nothing once warm.
    taken: Vec<Presentation>,
}

#[derive(Clone, Copy)]
struct Waiting {
    drawable: u64,
    /// The tick the frame was drawn on, in nanoseconds since the client started, and when it
    /// was drawn on this process's clock, from which its presentation's time is converted.
    tick: u64,
    drawn: Instant,
    /// Whether the frame came right after the one before it, with the ticks running.
    continues: bool,
    input: Option<Instant>,
}

impl Presents {
    /// Notes an input the operating system stamped at `stamped`. The oldest unanswered input
    /// stays, so that a click is timed from its press and not from its release.
    pub fn input(&mut self, stamped: Instant) {
        self.input = match self.input {
            Some(input) if stamped.saturating_duration_since(input) <= UNANSWERED => Some(input),
            _ => Some(stamped),
        };
    }

    /// A number that differs between two frames whose drawn records differ.
    pub fn content(draws: &[kit_frame::frame::Draw]) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        hasher.write(bytemuck::cast_slice(draws));
        hasher.finish()
    }

    /// Forgets the input waiting for a frame: none was wanted after it, so no frame answers it.
    pub fn idle(&mut self) {
        self.input = None;
    }

    /// Notes a frame drawn on the tick at `tick` into `drawable`, or into a surface that reports
    /// no presentations, where `monitor` counts it as shown at once. `content` is what `content`
    /// returned for its records: a frame whose content differs from the one before answers the
    /// waiting input, and an unchanged one leaves it waiting.
    pub fn drawn(
        &mut self,
        drawable: Option<u64>,
        tick: u64,
        continues: bool,
        content: u64,
        monitor: Option<&mut Samples>,
    ) {
        let changed = self.content.replace(content) != Some(content);
        let input = if changed { self.input.take() } else { None };
        let Some(drawable) = drawable else {
            if let Some(monitor) = monitor {
                monitor.shown(tick);
            }
            return;
        };
        if self.waiting.len() == WAITING {
            self.waiting.pop_front();
        }
        self.waiting.push_back(Waiting {
            drawable,
            tick,
            drawn: Instant::now(),
            continues,
            input,
        });
    }

    /// What `presentation` says of the frame it is for, or `None` when the display skipped that
    /// frame or the loop did not draw it.
    pub fn reached(&mut self, presentation: Presentation) -> Option<Reached> {
        let position =
            (self.waiting.iter()).position(|frame| frame.drawable == presentation.drawable)?;
        // Frames before it whose reports never came are given up.
        let frame = self.waiting.drain(..=position).next_back()?;
        let at = presentation.at?;
        let gap = (self.last.filter(|_| frame.continues))
            .map(|last| at.saturating_duration_since(last).as_nanos() as u64);
        self.last = Some(at);
        Some(Reached {
            at: frame.tick + at.saturating_duration_since(frame.drawn).as_nanos() as u64,
            gap,
            latency: frame
                .input
                .map(|input| at.saturating_duration_since(input).as_nanos() as u64),
        })
    }
}

impl<T: Ticks> FrameLoop<T> {
    /// Hands the monitor and the feed what the display did with the frames whose presentations
    /// have come in.
    pub(super) fn take_presentations(&mut self, draw: &mut impl Draw, monitoring: bool) {
        let mut taken = std::mem::take(&mut self.presents.taken);
        draw.presentations(&mut taken);
        for presentation in taken.drain(..) {
            if let Some(reached) = self.presents.reached(presentation) {
                if monitoring && let Some(monitor) = &mut self.monitor.samples {
                    monitor.reached(&reached);
                }
                self.feed.presented(&reached);
            }
        }
        self.presents.taken = taken;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const MS: u64 = 1_000_000;

    fn presented(drawable: u64, at: Option<Instant>) -> Presentation {
        Presentation { drawable, at }
    }

    #[test]
    fn a_frame_is_timed_from_its_input_and_the_frame_before() {
        let start = Instant::now();
        let mut presents = Presents::default();
        presents.drawn(Some(1), 0, false, 1, None);
        presents.input(start);
        presents.drawn(Some(2), 8 * MS, true, 2, None);
        presents.drawn(Some(3), 16 * MS, true, 3, None);

        let first = presents.reached(presented(1, Some(start))).unwrap();
        assert_eq!((first.gap, first.latency), (None, None));
        let second = start + Duration::from_millis(25);
        let reached = presents.reached(presented(2, Some(second))).unwrap();
        assert_eq!(reached.gap, Some(25 * MS));
        assert_eq!(reached.latency, Some(25 * MS), "from the input's stamp");
        // The third frame was skipped, so the fourth's gap spans it.
        assert_eq!(presents.reached(presented(3, None)), None);
        presents.drawn(Some(4), 24 * MS, true, 4, None);
        let fourth = presents
            .reached(presented(4, Some(second + Duration::from_millis(16))))
            .unwrap();
        assert_eq!((fourth.gap, fourth.latency), (Some(16 * MS), None));
    }

    #[test]
    fn a_frame_after_a_stop_or_an_unanswered_input_has_neither() {
        let start = Instant::now();
        let mut presents = Presents::default();
        presents.drawn(Some(1), 0, true, 1, None);
        presents.reached(presented(1, Some(start))).unwrap();
        // An input no frame was wanted for is not the next frame's.
        presents.input(start);
        presents.idle();
        presents.drawn(Some(2), 500 * MS, false, 2, None);
        let later = presents
            .reached(presented(2, Some(start + Duration::from_millis(500))))
            .unwrap();
        assert_eq!((later.gap, later.latency), (None, None));
        // A presentation for a frame the loop never drew says nothing.
        assert_eq!(presents.reached(presented(9, Some(start))), None);
    }

    #[test]
    fn a_press_is_answered_by_the_first_frame_whose_content_changed() {
        let start = Instant::now();
        let mut presents = Presents::default();
        presents.drawn(Some(1), 0, false, 1, None);
        presents.input(start);
        // Three frames that look the same, then the one that shows the response.
        for drawable in 2..=4 {
            presents.drawn(Some(drawable), drawable * 8 * MS, true, 1, None);
        }
        presents.drawn(Some(5), 40 * MS, true, 2, None);
        // The release is newer than the press and does not move the lag's start.
        presents.input(start + Duration::from_millis(20));

        for drawable in 1..=4 {
            let at = start + Duration::from_millis(drawable * 8);
            let reached = presents.reached(presented(drawable, Some(at))).unwrap();
            assert_eq!(reached.latency, None, "frame {drawable} shows no response");
        }
        let at = start + Duration::from_millis(250);
        let reached = presents.reached(presented(5, Some(at))).unwrap();
        assert_eq!(reached.latency, Some(250 * MS), "from the press");
    }

    #[test]
    fn an_input_followed_only_by_unchanged_frames_gives_no_sample() {
        let start = Instant::now();
        let mut presents = Presents::default();
        presents.drawn(Some(1), 0, false, 7, None);
        presents.input(start);
        for drawable in 2..=5 {
            presents.drawn(Some(drawable), drawable * 8 * MS, true, 7, None);
        }
        for drawable in 1..=5 {
            let at = start + Duration::from_millis(drawable * 8);
            let reached = presents.reached(presented(drawable, Some(at))).unwrap();
            assert_eq!(reached.latency, None);
        }
        // An input long after the first one that nothing answered is timed on its own.
        let later = start + Duration::from_secs(2);
        presents.input(later);
        presents.drawn(Some(6), 2000 * MS, true, 8, None);
        let at = later + Duration::from_millis(16);
        let reached = presents.reached(presented(6, Some(at))).unwrap();
        assert_eq!(reached.latency, Some(16 * MS));
    }
}
