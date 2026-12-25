//! The colors among the cards in a graveyard, for mana of those colors.
//!
//! Implements: none. `vellum_rules`' mana production owns the rule.

use vellum_card::{Filter, Words};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The colors, a bit each, of the cards in `player`'s graveyard that pass `filter`, one of
    /// type lines. A token or a copy there is no card (see CR 108.2).
    #[cold]
    #[inline(never)]
    pub fn graveyard_colors(
        &self,
        t: &GameTable,
        player: Seat,
        filter: Filter,
        words: &Words,
    ) -> u8 {
        self.graveyard(player)
            .iter()
            .filter(|&&slot| {
                let object = self.object(slot);
                !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && self.passes_printed(t, slot, filter, words)
            })
            .fold(0, |colors, &slot| colors | self.colors(t, slot).0)
    }
}
