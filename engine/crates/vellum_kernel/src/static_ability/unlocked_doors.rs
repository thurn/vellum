//! The number of unlocked doors among Rooms, which a card's amount reads as it resolves, as
//! the layers apply and off the battlefield alike.
//!
//! Implements: none. Counts the designations of Rooms; see CR 709.5.

use vellum_card::Door;

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// "The number of unlocked doors among [permanents]": each unlocked half of each Room in
    /// `slots` (see [CR 709.5c]): "A particular half of a permanent is said to be “unlocked”
    /// if it has the appropriate unlocked designation." A stack of identical tokens counts the
    /// doors of each token. A permanent that is no Room, or is face down, has none.
    ///
    /// [CR 709.5c]: https://yawgatog.com/resources/magic-rules/#R7095c
    #[must_use]
    pub fn unlocked_doors(&self, t: &GameTable, slots: Bitboard<L::Slot>) -> u64 {
        self.each_token(slots).sum(|slot| {
            self.room_face(t, slot).map_or(0, |up| {
                let unlocked = Door::BOTH.iter().filter(|door| door.is_unlocked(up));
                unlocked.map(|_| 1).sum()
            })
        })
    }
}
