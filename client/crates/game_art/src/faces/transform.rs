//! Which faces of a list transform into another.

use kit_ui::input::FaceId;
use vellum_protocol::card_records::CardEntry;

use super::FaceList;

impl FaceList {
    /// Records that the first of `entry`'s listed faces `ids` transforms into the second. A
    /// modal double-faced card has a layout of its own and does not.
    pub(super) fn add_transform(&mut self, entry: &CardEntry, ids: &[FaceId]) {
        if entry.layout == "transform"
            && let &[front, back] = ids
        {
            self.transforming.insert(front, back);
        }
    }

    /// The back face of `front`, if it is the front face of a card that transforms.
    /// Allocates nothing.
    #[must_use]
    pub fn transforms_into(&self, front: FaceId) -> Option<FaceId> {
        self.transforming.get(&front).copied()
    }
}
