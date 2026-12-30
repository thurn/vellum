//! What each player declared as attackers in the current combat phase, their number, their kinds
//! and their total power, which the end of that phase forgets where the counts beside them last the turn.
//! Also which creature is attacking alone.
//!
//! Implements: none. Stores the combat's activity that card abilities query.

use vellum_card::{Filter, Span};

use super::Count;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Table as _};
use crate::state::State;
use crate::table::{Capabilities, Capability, GameTable};

/// What a card may ask of an attacker that the state notes for the combat phase alone
/// ([`crate::effects::damage_sources::TurnFact`]).
const COMBAT_FACTS: Capabilities = Capabilities::any_of([
    Capability::EnlistedThisCombat,
    Capability::ReadsForcedAttacks,
]);

impl<L: Layout> State<L> {
    /// Whether `player` declared an attacker this combat that `filter` accepted as it was
    /// declared, for a filter some card of the game asks about
    /// ([`super::Tallies::attack_filters`]).
    pub fn attacked_with_kind_this_combat(
        &self,
        t: &GameTable,
        filter: &Filter,
        player: Seat,
    ) -> bool {
        self.noted_kind(
            t,
            Count::AttackerKindsThisCombat,
            t.tallies().attack_filters(),
            filter,
            player,
        )
    }

    /// Notes the total power of `attackers`, the creatures `player` declared, once the layers have
    /// their power as attacking creatures (see [CR 508.1k]). A creature with negative power takes
    /// it from the total (see [CR 107.1b]), and a total past the range a card can ask about is
    /// noted as the end of that range. Nothing, in a game no card of which asks.
    ///
    /// # Errors
    ///
    /// [`Full`] if the count has no place in this layout ([`State::count_by`]).
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    /// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
    #[cold]
    #[inline(never)]
    pub fn note_attacked_power(
        &mut self,
        t: &GameTable,
        player: Seat,
        attackers: Bitboard<L::Slot>,
    ) -> Result<(), Full> {
        // The order is nothing: each attacker adds to a sum.
        let total = attackers.fold(0_i64, |total, slot| {
            let each = i64::try_from(self.multiplicity(slot)).unwrap_or(i64::MAX);
            total.saturating_add(self.power(t, slot).to_i64().saturating_mul(each))
        });
        let total = total.clamp(0, i64::from(u8::MAX));
        let total = L::Count::try_from_i64(total).ok_or(Full::here())?;
        // The end of the combat keeps the total for later combats, and can't say that it has no room.
        self.count_by(
            t,
            Count::AttackedPowerEarlierCombats,
            player,
            L::Count::ZERO,
        )?;
        self.count_by(t, Count::AttackedPowerThisCombat, player, total)
    }

    /// Whether `player` declared attackers this combat with total power `least` or greater
    /// ([`State::note_attacked_power`]).
    pub fn attacked_with_total_power(&self, t: &GameTable, player: Seat, least: u8) -> bool {
        self.counted(t, Count::AttackedPowerThisCombat, Span::ThisTurn, player)
            .to_i64()
            >= i64::from(least)
    }

    /// Whether `player` declared attackers with total power `least` or greater in an earlier
    /// combat of this turn ([`Count::AttackedPowerEarlierCombats`]).
    pub fn attacked_with_total_power_earlier(
        &self,
        t: &GameTable,
        player: Seat,
        least: u8,
    ) -> bool {
        let count = Count::AttackedPowerEarlierCombats;
        self.counted(t, count, Span::ThisTurn, player).to_i64() >= i64::from(least)
    }

    /// Whether at least `others` creatures besides one of them were declared as attackers this
    /// combat, wherever they are now. Only the active player declares attackers (see CR 508.1).
    pub fn attacked_with_others(&self, t: &GameTable, others: u8) -> bool {
        let count = Count::AttackersDeclaredThisCombat;
        self.counted(t, count, Span::ThisTurn, self.turn.active())
            .to_i64()
            > i64::from(others)
    }

    /// Whether the creature in `slot` is attacking alone now (see [CR 506.5]): "A creature is
    /// attacking alone if it's attacking but no other creatures are." A stack of tokens is
    /// several creatures.
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    pub fn is_attacking_alone(&self, slot: L::Slot) -> bool {
        self.object(slot).is_attacking()
            && self.multiplicity(slot) == 1
            && !(self.battlefield().iter())
                .any(|&other| other != slot && self.object(other).is_attacking())
    }

    /// Whether the creature in `slot` is blocking alone now (see [CR 506.5]): "A creature is
    /// blocking alone if it's blocking but no other creatures are." The creatures of every
    /// defending player count, and a stack of tokens is several creatures.
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    #[cold]
    #[inline(never)]
    pub fn is_blocking_alone(&self, slot: L::Slot) -> bool {
        self.object(slot).is_blocking()
            && self.multiplicity(slot) == 1
            && !(self.battlefield().iter())
                .any(|&other| other != slot && self.object(other).is_blocking())
    }

    /// Forgets the kinds of attacker declared this combat, their total power, which creatures
    /// they were, which of them enlisted a creature or had to attack, and which cards were put into a graveyard, as the combat phase ends. In a game
    /// whose cards do not ask it costs a few loads of the table.
    #[inline]
    pub fn forget_combat_attackers(&mut self, t: &GameTable) {
        if t.can(Capability::CombatDeclarations) {
            self.forget_declarations();
        }
        if t.can(Capability::AttackedThisCombat) {
            self.forget_attacked_this_combat();
            self.clear_this_turn(t, Count::AttackersDeclaredThisCombat);
        }
        if t.can_any(COMBAT_FACTS) {
            self.effects.forget_combat_facts();
        }
        if t.can(Capability::ReadsEarlierBlocks) {
            self.forget_block_pairs();
        }
        if t.can(Capability::ReadsCombatArrivals) {
            self.forget_combat_arrivals();
        }
        self.clear_this_turn(t, Count::AttackerKindsThisCombat);
        self.clear_this_turn(t, Count::AttackedPlayersThisCombat);
        if (t.tally_place(Count::AttackedPowerThisCombat, Span::ThisTurn)).is_some() {
            self.forget_attacked_power(t);
        }
    }

    /// Forgets the total power each player declared this combat, first keeping it as the greatest
    /// of the turn's earlier combats if it is and a card of the game asks for that
    /// ([`Count::AttackedPowerEarlierCombats`]).
    #[cold]
    #[inline(never)]
    fn forget_attacked_power(&mut self, t: &GameTable) {
        let place = |count| t.tally_place(count, Span::ThisTurn).map(usize::from);
        if let (Some(now), Some(earlier)) = (
            place(Count::AttackedPowerThisCombat),
            place(Count::AttackedPowerEarlierCombats),
        ) {
            for row in self.trackers.counts.as_mut_slice() {
                let row = row.as_mut();
                // An attack needed room for both ([`State::note_attacked_power`]).
                if let Some(&declared) = row.get(now)
                    && let Some(greatest) = row.get_mut(earlier)
                {
                    *greatest = (*greatest).max(declared);
                }
            }
        }
        self.clear_this_turn(t, Count::AttackedPowerThisCombat);
    }

    /// Clears each player's `count` of this turn, if a card of the game reads it.
    #[inline]
    fn clear_this_turn(&mut self, t: &GameTable, count: Count) {
        if let Some(place) = t.tally_place(count, Span::ThisTurn) {
            for row in self.trackers.counts.as_mut_slice() {
                if let Some(noted) = row.as_mut().get_mut(usize::from(place)) {
                    *noted = L::Count::ZERO;
                }
            }
        }
    }
}
