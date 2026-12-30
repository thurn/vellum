//! Drawing from the bottom of a library, for an effect that says a drawn card comes from there.
//!
//! Implements: none. A draw is [`State::draw`]'s, and this changes only which card it takes.

use super::Place;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};

impl<L: Layout> State<L> {
    /// [`State::draw`], but of the bottom card of the library: "You draw cards from the bottom of
    /// your library rather than the top." In a format with one shared library it is the bottom
    /// card of that one. A draw from an empty library is recorded as [`State::draw`] records it
    /// (see CR 121.4).
    #[cold]
    #[inline(never)]
    pub fn draw_from_bottom(
        &mut self,
        sink: &mut Sink<L>,
        player: Seat,
    ) -> Result<Option<L::Slot>, Full> {
        let bottom =
            (self.library_from_top(player).rev()).find(|&slot| self.card_behind(slot).is_some());
        let Some(slot) = bottom else {
            return self.draw(sink, player);
        };
        // A card drawn from the shared library is the drawing player's.
        if self.shares_zones() {
            self.claim(slot, player);
        }
        self.move_object(sink, slot, Zone::Hand, Place::Top)?;
        Ok(Some(slot))
    }
}
