//! When the frames the loop drew reached the display, where the surface reports it
//! (`vellum_render::Presentation`), and how old the newest input each one answered was by then.
//!
//! A frame counter fed by submissions can read 120 while a dragged card lags the cursor or moves
//! in uneven steps: the window server may hold a drawable for a refresh or skip it, and a frame
//! submitted on time can still show a pointer position read long before. The gap between two
//! frames reaching the display measures the steps, and the time from an input's operating-system
//! stamp to the display showing the first frame drawn after it measures the lag.

use std::collections::VecDeque;
use std::time::Instant;

use vellum_render::Presentation;

use crate::performance::Samples;

use super::{Draw, FrameLoop, Ticks};

/// The most frames kept waiting for their presentation. Metal reports each within a few
/// refreshes, so more than this means the reports for the oldest never came.
const WAITING: usize = 16;

/// What the display did with one frame the loop drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    /// When the frame appeared, in nanoseconds since the client started.
    pub at: u64,
    /// The time since the frame before it appeared, when the loop drew the two one after the
    /// other without its ticks stopping in between. A skipped frame between them lengthens it.
    pub gap: Option<u64>,
    /// The time from the operating system's stamp on the newest input the frame was drawn
    /// after, to the frame appearing. `None` when no stamped input came since the frame before.
    pub latency: Option<u64>,
}

/// The frames waiting for their presentation and the input the next one will answer.
#[derive(Default)]
pub(super) struct Presents {
    waiting: VecDeque<Waiting>,
    /// When the last frame appeared.
    last: Option<Instant>,
    /// The newest stamp on an input that came since the last frame was drawn.
    input: Option<Instant>,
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
    /// Notes an input the operating system stamped at `stamped`.
    pub fn input(&mut self, stamped: Instant) {
        self.input = Some(self.input.map_or(stamped, |input| input.max(stamped)));
    }

    /// Forgets the input waiting for a frame: none was wanted after it, so no frame answers it.
    pub fn idle(&mut self) {
        self.input = None;
    }

    /// Notes a frame drawn on the tick at `tick` into `drawable`, or into a surface that reports
    /// no presentations, where `monitor` counts it as shown at once.
    pub fn drawn(
        &mut self,
        drawable: Option<u64>,
        tick: u64,
        continues: bool,
        monitor: Option<&mut Samples>,
    ) {
        let input = self.input.take();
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
        presents.drawn(Some(1), 0, false, None);
        presents.input(start);
        presents.drawn(Some(2), 8 * MS, true, None);
        presents.drawn(Some(3), 16 * MS, true, None);

        let first = presents.reached(presented(1, Some(start))).unwrap();
        assert_eq!((first.gap, first.latency), (None, None));
        let second = start + Duration::from_millis(25);
        let reached = presents.reached(presented(2, Some(second))).unwrap();
        assert_eq!(reached.gap, Some(25 * MS));
        assert_eq!(reached.latency, Some(25 * MS), "from the input's stamp");
        // The third frame was skipped, so the fourth's gap spans it.
        assert_eq!(presents.reached(presented(3, None)), None);
        presents.drawn(Some(4), 24 * MS, true, None);
        let fourth = presents
            .reached(presented(4, Some(second + Duration::from_millis(16))))
            .unwrap();
        assert_eq!((fourth.gap, fourth.latency), (Some(16 * MS), None));
    }

    #[test]
    fn a_frame_after_a_stop_or_an_unanswered_input_has_neither() {
        let start = Instant::now();
        let mut presents = Presents::default();
        presents.drawn(Some(1), 0, true, None);
        presents.reached(presented(1, Some(start))).unwrap();
        // An input no frame was wanted for is not the next frame's.
        presents.input(start);
        presents.idle();
        presents.drawn(Some(2), 500 * MS, false, None);
        let later = presents
            .reached(presented(2, Some(start + Duration::from_millis(500))))
            .unwrap();
        assert_eq!((later.gap, later.latency), (None, None));
        // A presentation for a frame the loop never drew says nothing.
        assert_eq!(presents.reached(presented(9, Some(start))), None);
    }
}
