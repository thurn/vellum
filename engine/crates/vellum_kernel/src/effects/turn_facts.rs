//! Two facts of this turn that a card may ask about, each a [`TurnFact`] among the effects: the
//! greatest mana value that a permanent noted of the cards put into exile
//! ([`vellum_card::Amount::GreatestExiledThisTurn`]), and which players a player attacked with
//! creatures of a kind ([`vellum_card::Condition::AttackedPlayerThisTurnWith`]). Both end as the
//! next turn begins.
//!
//! What a permanent noted is an entry on that permanent, so it ends as the permanent leaves, and
//! one that returns has noted nothing (see CR 400.7). An attack is an entry on the attacking
//! player, so it outlives the creature and the player it attacked.
//!
//! Implements: none. Stores what moves between zones and the declaration of attackers note.

use vellum_card::Filter;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

use super::damage_sources::TurnFact;
use super::{Affects, Continuous, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Has the permanent `noter` note `value`, the mana value of a card put into exile
    /// ([`vellum_card::Amount::GreatestExiledThisTurn`]). Only the greatest is kept, and a 0
    /// changes nothing. The layers read it, so their results are then stale.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_exiled_mana_value(
        &mut self,
        noter: ObjectRef<L>,
        value: L::Count,
    ) -> Result<(), Full> {
        if value <= self.greatest_exiled(noter) {
            return Ok(());
        }
        self.flags.derived_dirty = true;
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::TurnFact(TurnFact::GreatestExiled(object, greatest)) = &mut e.payload
                && *object == noter
            {
                *greatest = value;
                return Ok(());
            }
        }
        self.start_effect(
            self.card(noter.slot),
            Continuous::TurnFact(
                Affects::Object {
                    slot: noter.slot,
                    incarnation: noter.incarnation,
                },
                TurnFact::GreatestExiled(noter, value),
            ),
            Duration::Indefinite,
        )
    }

    /// The greatest mana value that the permanent `noter` has noted this turn
    /// ([`State::note_exiled_mana_value`]), and 0 before it notes one. With nothing noted in the
    /// game, one AND.
    pub fn greatest_exiled(&self, noter: ObjectRef<L>) -> L::Count {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| {
                if let Payload::TurnFact(TurnFact::GreatestExiled(object, greatest)) = e.payload
                    && object == noter
                {
                    Some(greatest)
                } else {
                    None
                }
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Notes that the active player attacks `defender` with the creature in `slot`, for each kind
    /// of attacker a card asks about ([`crate::trackers::Tallies::attack_filters`]) that it is now
    /// (see CR 508.6). A kind that has already attacked that player this turn adds nothing.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room, or a kind's number is past the bits of
    /// [`Layout::Count`].
    #[cold]
    #[inline(never)]
    pub fn note_attacked_with(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        defender: Seat,
    ) -> Result<(), Full> {
        let player = self.turn().active();
        let kinds = self.kinds_accepting(t, t.tallies().attack_filters(), player, slot)?;
        if kinds.to_i64() & !self.kinds_that_attacked(player, defender) == 0 {
            return Ok(());
        }
        self.start_effect(
            self.card(slot),
            Continuous::TurnFact(
                Affects::Player(player),
                TurnFact::Attacked(self.object_ref(slot), defender, kinds),
            ),
            Duration::Indefinite,
        )
    }

    /// The kinds of creature with which `player` attacked `defender` this turn, one bit each.
    fn kinds_that_attacked(&self, player: Seat, defender: Seat) -> i64 {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .filter(|e| e.affected == Affects::Player(player))
            .fold(0, |all, e| {
                if let Payload::TurnFact(TurnFact::Attacked(_, attacked, kinds)) = e.payload
                    && attacked == defender
                {
                    all | kinds.to_i64()
                } else {
                    all
                }
            })
    }

    /// Whether `player` attacked `defender` this turn with a creature that `filter` accepted as it
    /// was declared ([`vellum_card::Condition::AttackedPlayerThisTurnWith`]), though it or either
    /// player may have left since.
    #[cold]
    #[inline(never)]
    pub fn attacked_player_with(
        &self,
        t: &GameTable,
        player: Seat,
        filter: &Filter,
        defender: Seat,
    ) -> bool {
        let kind = (t.tallies().attack_filters().iter()).position(|&asked| asked == filter);
        kind.is_some_and(|kind| self.kinds_that_attacked(player, defender) >> kind & 1 != 0)
    }
}
