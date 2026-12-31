//! Costs to attack where a team shares its turns. Each active player pays for the creatures they
//! control, with their own mana, life and permanents, so what the team declares together can be paid
//! for if each of them can pay their part (see CR 508.1h and see CR 805.10b).
//!
//! Implements: none. Asks for `combat::attack_cost`, its parent module.

use super::super::shared_attack::{attackers_of, attacking_player, next_paying, of_player};
use super::{AttackCosts, attacking, attacking_at_a_cost, pays_without};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana::Funds;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> AttackCosts<L> {
    /// These, which are of the player declaring now, with those of each of their teammates.
    #[cold]
    #[inline(never)]
    pub(super) fn with_teammates(
        mut self,
        s: &State<L>,
        t: &GameTable,
    ) -> Result<AttackCosts<L>, Full> {
        let others = s.active_players().without(attacking_player(s));
        for player in others.in_seat_order() {
            let theirs = Self::paid_by(s, t, player, &self.prices, self.walker)?;
            self.teammates.push(theirs);
        }
        Ok(self)
    }

    /// [`AttackCosts::pays`] where each active player pays for their own part of `attackers`. Of the
    /// `n` creatures that attack at a cost, those that no count of a teammate's creatures explains are
    /// the declaring player's.
    #[cold]
    #[inline(never)]
    pub(super) fn each_pays(
        &self,
        s: &State<L>,
        t: &GameTable,
        n: u64,
        attackers: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        let new = attackers & !attacking(s);
        let mut left = n;
        for theirs in &self.teammates {
            let player = theirs.funds.player();
            let added = if self.new_attackers_pay() {
                let added = of_player(s, new, player).one_per_stack().count();
                u64::from(added)
            } else {
                0
            };
            let paying = attacking_at_a_cost(s, t, attackers_of(s, player)) + added;
            left = left.saturating_sub(paying);
            if !theirs.pays_alone(s, t, paying, of_player(s, attackers, player))? {
                return Ok(false);
            }
        }
        let own = of_player(s, attackers, self.funds.player());
        self.pays_alone(s, t, left, own)
    }

    /// What the controller of the creature in `slot` pays with.
    #[inline]
    pub(super) fn funds_for(&self, s: &State<L>, slot: L::Slot) -> &Funds<L> {
        if self.teammates.is_empty() {
            return &self.funds;
        }
        let player = s.controller(slot);
        (self.teammates.iter())
            .map(|theirs| &theirs.funds)
            .find(|funds| funds.player() == player)
            .unwrap_or(&self.funds)
    }
}

/// The active players before the one who pays next for their attackers, once those of `done` have
/// ([`next_paying`]). `None` if nobody is left to pay.
///
/// Every part could be paid for as it was declared. What a teammate did since, such as paying life
/// that the team shares or an optional cost, may have used what this player needs. Their creatures
/// then don't attack: "Partial payments are not allowed" (see CR 508.1j).
pub(super) fn next_able<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: PlayerSet,
) -> Result<Option<PlayerSet>, Full> {
    while let Some((player, before)) = next_paying(s, done) {
        let attackers = attackers_of(s, player);
        // What they owe besides mana is checked where it is asked for (`attack_parts`).
        if pays_without(s, t, player, attackers, Bitboard::EMPTY)? {
            return Ok(Some(before));
        }
        super::super::departed::withdraw(s, attackers);
        layers::refresh(s, t, sink)?;
        done = before;
        done.insert(player);
    }
    Ok(None)
}
