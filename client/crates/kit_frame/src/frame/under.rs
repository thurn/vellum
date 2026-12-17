//! An overlay drawn over a frame held still beneath it (`Frame::under`). The bug report shows
//! the frame that was on screen when it opened, unchanged, under its own controls: the client
//! keeps building frames as usual, so that the report's layout and input work as they always do,
//! but each finished frame keeps only the overlay's records, and the renderer draws the held
//! frame first and those records over it.

use super::order::record_index;
use super::{Frame, FrameBuilder};

/// Which of a frame's records are an overlay drawn over the frame held beneath it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Overlay {
    /// The frame draws all its records, as usual.
    Whole,
    /// While the frame is built: the push indexes of the overlay's records, from the first to
    /// one past the last (`FrameBuilder::over_under`).
    Marked(u32, u32),
    /// The finished frame keeps only the overlay's records, drawn over `Frame::under`.
    Kept,
}

impl Frame {
    /// Whether the frame holds only an overlay, drawn over the frame held beneath it
    /// (`Frame::under`).
    #[must_use]
    pub fn over_under(&self) -> bool {
        self.overlay == Overlay::Kept
    }
}

impl FrameBuilder<'_> {
    /// How many records have been pushed so far, the mark that `over_under` takes.
    #[must_use]
    pub fn pushed(&self) -> u32 {
        super::index(self.frame.draws.len())
    }

    /// Records that the records pushed from `from` until now are an overlay to draw over the
    /// frame held beneath this one (`Frame::under`), and that the rest are not drawn. A frame
    /// with nothing held beneath it draws all its records as usual.
    pub fn over_under(&mut self, from: u32) {
        self.frame.overlay = Overlay::Marked(from, self.pushed());
    }
}

/// Keeps only the overlay's records of a frame whose overlay `FrameBuilder::over_under` marked,
/// when a frame is held beneath it, once `finish` has put the records in drawing order.
pub(super) fn keep_overlay(frame: &mut Frame) {
    let Overlay::Marked(from, to) = frame.overlay else {
        return;
    };
    frame.overlay = Overlay::Whole;
    if frame.under.is_none() {
        return;
    }
    let kept: Vec<bool> = (frame.scratch.keys.iter())
        .map(|&key| (from as usize..to as usize).contains(&record_index(key)))
        .collect();
    // What lay under a backdrop filter is part of the held frame now.
    frame.backdrop = None;
    frame.keep_kept(&kept);
    frame.overlay = Overlay::Kept;
}
