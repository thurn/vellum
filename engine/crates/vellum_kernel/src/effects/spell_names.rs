//! Which names the spells cast this turn had: "if it has the same name as a spell that was cast
//! this turn".
//!
//! Each name is one entry for each player who cast it, with the payload [`Payload::SpellCast`] of the copiable
//! values that the spell had as it was cast and the names a sticker had given it, so it outlives the spell, whatever becomes of it. The
//! entry is on the player who cast the spell, so a card can ask about one player's spells or
//! anyone's. A copy that was not cast is never noted (see CR 707.10). The entries end
//! as the next turn begins and not in the cleanup step, where a spell may still be cast. They are
//! written only in a game with [`crate::Capability::TracksSpellNamesCastThisTurn`].
//!
//! Implements: none. Records the names of the spells that the rules cast.

use crate::filter::{Names, same_name};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::last_known::ChangedNames as _;
use crate::layout::Layout;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

use super::{Affects, Continuous, Kinds, Payload};

/// Whether `payload` records a spell that had one of `names` as it was cast.
fn had_name_of<L: Layout>(t: &GameTable, payload: Payload<L>, names: Names) -> bool {
    matches!(payload, Payload::SpellCast(spell, changed)
        if same_name(names, changed.names().or_own(|| spell.names(t))))
}

impl<L: Layout> State<L> {
    /// Notes the names of the spell in `slot`, which `caster` has just cast (see CR 601.2i). A spell
    /// with no name, as one cast face down has none, or with names that are noted of them already,
    /// adds nothing. [`Full`] if the Effects store has no room for it.
    #[cold]
    #[inline(never)]
    pub fn note_spell_names(
        &mut self,
        t: &GameTable,
        caster: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let spell = self.copiable(slot);
        let changed = self.names_to_keep(t, slot)?;
        let names = changed.names().or_own(|| spell.names(t));
        if names
            .own()
            .all(|name| self.player_cast_name(t, caster, [Some(name), None].into()))
        {
            return Ok(());
        }
        self.start_effect(
            spell.card(),
            Continuous::SpellCast(caster, spell, changed),
            Duration::Indefinite,
        )
    }

    /// Whether an object with these `names` has the same name as a spell that was cast this turn
    /// ([`vellum_card::Filter::SameNameAsSpellCastThisTurn`]). One with no name never does (see CR
    /// 201.2a).
    #[cold]
    #[inline(never)]
    pub fn shares_name_with_cast(&self, t: &GameTable, names: Names) -> bool {
        (self.effects.of(Kinds::SPELL_CAST).iter()).any(|e| had_name_of(t, e.payload, names))
    }

    /// [`State::shares_name_with_cast`] of the spells that `player` cast
    /// ([`vellum_card::Condition::PlayerCastSameNameThisTurn`]).
    #[cold]
    #[inline(never)]
    pub fn player_cast_name(&self, t: &GameTable, player: Seat, names: Names) -> bool {
        (self.effects.of(Kinds::SPELL_CAST).iter())
            .filter(|e| e.affected == Affects::Player(player))
            .any(|e| had_name_of(t, e.payload, names))
    }
}
