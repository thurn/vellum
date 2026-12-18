//! Holding back the board-size scans, so that a picture or a story can show cards whose art is
//! still loading.

use kit_ui::input::FaceId;

use super::Faces;

impl Faces {
    /// Makes every card's scan arrive late, so that a picture or a story can show cards whose
    /// scans are still loading (the `scans` action of a drive script): forgets every face's
    /// board-size layer, and from `now` turns away each board-size layer the host delivers
    /// (`held`) until `delay` nanoseconds have passed. The faces come back in four waves, at a
    /// quarter, a half, three quarters and all of `delay`, so the cards of a hand arrive at
    /// different times as they do from a cold cache. A host announces a layer it uploaded again
    /// while the client lacks it, so each face lands once its wave has passed.
    pub fn hold_scans(&mut self, now: u64, delay: u64) {
        self.board.fill(None);
        self.held = Some((now, delay));
    }

    /// Whether a board-size layer of `face` delivered at `now` is turned away (`hold_scans`).
    #[must_use]
    pub fn held(&self, face: FaceId, now: u64) -> bool {
        self.held.is_some_and(|(since, delay)| {
            let wave = u64::from(face.0 % 4 + 1);
            now < since.saturating_add(delay / 4 * wave)
        })
    }
}
