//! Which names the spells cast this turn had: "if it has the same name as a spell that was cast
//! this turn".
//!
//! Each name is one entry on the game, with the payload [`Payload::SpellCast`] of the copiable
//! values that the spell had as it was cast, so it outlives the spell, whatever becomes of it. Any
//! player's spell counts. A copy that was not cast is never noted (see CR 707.10). The entries end
//! as the next turn begins and not in the cleanup step, where a spell may still be cast. They are
//! written only in a game with [`crate::Capability::TracksSpellNamesCastThisTurn`].
//!
//! Implements: none. Records the names of the spells that the rules cast.

use crate::filter::{Names, same_name};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

use super::{Continuous, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Notes the names of the spell in `slot`, which has just become cast (see CR 601.2i). A spell
    /// with no name, as one cast face down has none, or with names that are noted already, adds
    /// nothing. [`Full`] if the Effects store has no room for it.
    #[cold]
    #[inline(never)]
    pub fn note_spell_names(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let spell = self.copiable(slot);
        let mut names = spell.names(t).into_iter().flatten();
        if names.all(|name| self.shares_name_with_cast(t, [Some(name), None])) {
            return Ok(());
        }
        self.start_effect(
            spell.card(),
            Continuous::SpellCast(spell),
            Duration::Indefinite,
        )
    }

    /// Whether an object with these `names` has the same name as a spell that was cast this turn
    /// ([`vellum_card::Filter::SameNameAsSpellCastThisTurn`]). One with no name never does (see CR
    /// 201.2a).
    #[cold]
    #[inline(never)]
    pub fn shares_name_with_cast(&self, t: &GameTable, names: Names) -> bool {
        (self.effects.of(Kinds::SPELL_CAST).iter()).any(
            |e| matches!(e.payload, Payload::SpellCast(spell) if same_name(names, spell.names(t))),
        )
    }
}
