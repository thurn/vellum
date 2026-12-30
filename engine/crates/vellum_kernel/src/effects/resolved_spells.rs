//! Which spell names each player has successfully resolved this game, and the copiable values
//! captured on their first resolution, for paradigm (see [CR 702.192a]).
//!
//! Each distinct spell name a player resolves is one [`Payload::SpellResolved`] entry on that
//! player with [`Duration::Indefinite`]. Entries are written only in a game with
//! [`crate::Capability::Paradigm`], are never expired at turn boundaries, and preserve their
//! relative order per player so a paradigm delayed trigger can name its entry by ordinal.
//!
//! Implements: none. Records the names and copiable values of spells that the rules resolve.
//!
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a

use crate::copiable::Copiable;
use crate::filter::{Names, same_name};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

use super::{Affects, Continuous, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Notes that `controller` successfully resolved a spell with `copiable` values this game
    /// (see [CR 702.192a]). Returns `Ok(Some(ordinal))` when this is the first time `controller`
    /// has resolved a spell with any of those names, where `ordinal` is the 0-based index among
    /// `controller`'s recorded entries for [`State::resolved_spell`]. A spell with no name (see
    /// CR 201.2a) or a name `controller` has already resolved adds nothing and returns `Ok(None)`.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room for the entry.
    ///
    /// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
    #[cold]
    #[inline(never)]
    pub fn note_spell_resolved(
        &mut self,
        t: &GameTable,
        controller: Seat,
        copiable: Copiable<L>,
    ) -> Result<Option<usize>, Full> {
        let names = copiable.names(t);
        if names.iter().all(Option::is_none) {
            return Ok(None);
        }
        if self.player_resolved_name(t, controller, names.into()) {
            return Ok(None);
        }
        let ordinal = self
            .effects
            .of(Kinds::SPELL_RESOLVED)
            .iter()
            .filter(|e| e.affected == Affects::Player(controller))
            .count();
        self.start_effect(
            copiable.card(),
            Continuous::SpellResolved(controller, copiable),
            Duration::Indefinite,
        )?;
        Ok(Some(ordinal))
    }

    /// Whether `player` has already successfully resolved a spell sharing a name with `names`
    /// this game (see [CR 702.192a]). A spell with no name never matches (see CR 201.2a).
    ///
    /// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
    #[cold]
    #[inline(never)]
    pub fn player_resolved_name(&self, t: &GameTable, player: Seat, names: Names) -> bool {
        (self.effects.of(Kinds::SPELL_RESOLVED).iter())
            .filter(|e| e.affected == Affects::Player(player))
            .any(|e| {
                matches!(e.payload, Payload::SpellResolved(spell) if same_name(names, spell.names(t)))
            })
    }

    /// The `ordinal`-th spell's copiable values recorded for `player` by
    /// [`State::note_spell_resolved`].
    #[cold]
    #[inline(never)]
    pub fn resolved_spell(&self, player: Seat, ordinal: usize) -> Option<Copiable<L>> {
        self.effects
            .of(Kinds::SPELL_RESOLVED)
            .iter()
            .filter(|e| e.affected == Affects::Player(player))
            .nth(ordinal)
            .and_then(|e| {
                if let Payload::SpellResolved(spell) = e.payload {
                    Some(spell)
                } else {
                    None
                }
            })
    }
}
