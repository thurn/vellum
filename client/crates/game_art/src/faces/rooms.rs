//! Where each room of a dungeon is on its card's scan, as the card store measures it, so that
//! a room chooser can outline the room each option stands for on the shared dungeon card.

use kit_base::geometry::Rect;
use kit_ui::input::FaceId;
use vellum_protocol::card_records::RoomArea;

use super::FaceList;

impl FaceList {
    /// Keeps the rooms of the dungeon face `face`, which its record lists. Does nothing for a
    /// face with no rooms.
    pub(super) fn add_rooms(&mut self, face: FaceId, rooms: &[RoomArea]) {
        if !rooms.is_empty() && !self.rooms.iter().any(|(listed, _)| *listed == face) {
            self.rooms.push((face, rooms.to_vec()));
        }
    }

    /// The rectangle the room named `room` takes up on the dungeon face `face`, as shares of
    /// the face's width and height from its top left corner. `None` when the face is not a
    /// dungeon's or its record has no such room.
    #[must_use]
    pub fn room_area(&self, face: FaceId, room: &str) -> Option<Rect> {
        let (_, rooms) = self.rooms.iter().find(|(listed, _)| *listed == face)?;
        let [left, top, right, bottom] = rooms.iter().find(|r| r.name == room)?.area;
        let share = |thousandths: u16| f32::from(thousandths) / 1000.0;
        Some(Rect {
            x: share(left),
            y: share(top),
            width: share(right.saturating_sub(left)),
            height: share(bottom.saturating_sub(top)),
        })
    }
}
