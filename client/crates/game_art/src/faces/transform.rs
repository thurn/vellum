//! Which faces of a list transform into another.

use kit_ui::input::FaceId;
use vellum_protocol::card_records::CardEntry;
use vellum_protocol::protocol::ObjectView;

use super::FaceList;

impl FaceList {
    /// Records that the first of `entry`'s listed faces `ids` transforms into the second. A
    /// modal double-faced card has a layout of its own and does not.
    pub(super) fn add_transform(&mut self, entry: &CardEntry, ids: &[FaceId]) {
        let &[front, back] = ids else {
            return;
        };
        // Two unrelated tokens can share a piece of paper. As in the card builder, only
        // link them when the front actually transforms.
        if entry.layout == "transform"
            || (entry.layout == "double_faced_token"
                && entry.faces[0]
                    .oracle_text
                    .as_deref()
                    .is_some_and(|text| text.contains("Transform this")))
        {
            self.transforming.insert(front, back);
        }
    }

    /// A token keeps its printing key when it turns over. Both the board and the
    /// inspector need the face it currently shows from that same printing.
    pub(super) fn token_face(&self, object: &ObjectView) -> Option<FaceId> {
        let front = self.find(object.token_printing.as_deref()?)?;
        if object.transformed {
            self.transforms_into(front)
        } else {
            Some(front)
        }
    }

    /// The back face of `front`, if it is the front face of a card that transforms.
    /// Allocates nothing.
    #[must_use]
    pub fn transforms_into(&self, front: FaceId) -> Option<FaceId> {
        self.transforming.get(&front).copied()
    }
}
