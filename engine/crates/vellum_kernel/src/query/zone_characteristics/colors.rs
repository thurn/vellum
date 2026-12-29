//! The colors of an object off the battlefield, by its own text and the color chosen for a commander.
//!
//! Implements: none. Reads the definitions of `crate::copiable` and `crate::command_zone`.

use vellum_card::{Colors, Modification, Words};

use super::self_static_parts;
use crate::copiable::Copiable;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Color changes from the card's own text, after its characteristic-defining abilities.
    #[cold]
    #[inline(never)]
    pub(crate) fn colors_without_reach(&self, t: &GameTable, slot: L::Slot) -> Colors {
        self.colors_of(t, slot, self.copiable(slot), || self.words_of(slot))
    }

    /// Reads the characteristic-defining and other color abilities of the face being evaluated, that
    /// of the object in `slot`, and the color chosen for it as a commander.
    pub(super) fn colors_of(
        &self,
        t: &GameTable,
        slot: L::Slot,
        what: Copiable<L>,
        words: impl FnOnce() -> Words,
    ) -> Colors {
        let mut colors = (self.defined_commander_color(t, slot)).unwrap_or_else(|| what.colors(t));
        if what.facts(t).has_off_battlefield_static() {
            let words = words();
            for part in self_static_parts(what, t) {
                if let Modification::AddColorWords(added) = part {
                    colors = colors.union(added.read(&words));
                }
            }
        }
        colors
    }
}
