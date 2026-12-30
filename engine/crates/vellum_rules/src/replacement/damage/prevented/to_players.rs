//! How much of the damage that would be dealt to each player at one time each effect prevented, for the
//! abilities that trigger on it ([`vellum_card::TriggerEvent::DamagePreventedTo`]).
//!
//! Implements: CR 615.13

use vellum_kernel::Number as _;

use super::super::{Candidate, Change, Taken};
use super::Prevented;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::table::{Capability, GameTable};

impl Change {
    /// Whether what it takes from the damage is prevented, not dealt to something else, replaced by
    /// something that is no damage, or never dealt as its source deals less.
    fn is_prevention(self) -> bool {
        match self {
            Change::PreventAll
            | Change::PreventLinked
            | Change::PreventNextTime
            | Change::PreventSome
            | Change::PreventEach(_)
            | Change::MayPreventEach(_)
            | Change::PreventOfSource(_)
            | Change::PreventAllBut(_)
            | Change::PreventUpTo(_)
            | Change::ShieldCounter { .. }
            | Change::PreventForCounters { .. }
            | Change::PreventForCounter { .. }
            | Change::PreventForShuffle { .. }
            | Change::PreventForRemoval { .. }
            | Change::PreventForControl { .. }
            | Change::PreventForTrigger { .. }
            | Change::PreventAndThen(_)
            | Change::PreventByShieldAndThen { .. }
            | Change::PreventForDraw { .. }
            | Change::PreventForSourceDraw => true,
            Change::Half { prevents } => prevents,
            Change::PreventForMill { cards, .. } => match cards {
                Taken::Mill { instead } | Taken::ExileTop { instead } => !instead,
                Taken::ExileFromGraveyard => true,
                Taken::MillForCounters(_) | Taken::ExileFromGraveyardOrLose => false,
            },
            Change::Multiply(_)
            | Change::MultiplyNext(_)
            | Change::Exactly(_)
            | Change::Plus(_)
            | Change::Less(_)
            | Change::AtLeast(_)
            | Change::AtMost(_)
            | Change::RedirectTo { .. }
            | Change::RedirectToChosen
            | Change::RedirectToController
            | Change::RedirectToSourceController
            | Change::RedirectNext
            | Change::RedirectNextEvent
            | Change::MayTake
            | Change::AlsoDealt
            | Change::RemoveCounters { .. }
            | Change::AsCounters { .. }
            | Change::AsCountersOnThis { .. }
            | Change::InsteadSacrifice
            | Change::DestroyInstead => false,
        }
    }
}

impl<L: Layout> Prevented<L> {
    /// Adds what the effect `by` prevented of the damage that would be dealt `to` a player, which was
    /// `before` and is `after`, for each token of the stack that the damage stands for one of.
    /// Damage that can't be prevented is as much after it (see CR 615.12).
    #[inline]
    pub(in crate::replacement::damage) fn count_prevented(
        &mut self,
        t: &GameTable,
        to: Recipient<L>,
        by: &Candidate<L::Slot>,
        (before, after): (L::Count, L::Count),
    ) -> Result<(), Full> {
        let Recipient::Player(player) = to else {
            return Ok(());
        };
        if !t.can(Capability::DamagePrevented) || after >= before || !by.change.is_prevention() {
            return Ok(());
        }
        let amount = crate::combat::stacks::scale_damage::<L>(before - after, self.tokens);
        let mut rows = self.to_players.iter_mut();
        if let Some((.., sum)) = rows.find(|(of, key, _)| (*of, *key) == (player, by.key)) {
            *sum = sum.checked_add(amount).ok_or_else(Full::here)?;
        } else {
            self.to_players.push((player, by.key, amount));
        }
        Ok(())
    }

    /// Offers what each effect prevented of the damage to each player to the abilities that trigger
    /// on it, once for all of the damage dealt at one time ([CR 615.13]): "Such an ability triggers each
    /// time a prevention effect is applied to one or more simultaneous damage events and prevents
    /// some or all of that damage."
    ///
    /// [CR 615.13]: https://yawgatog.com/resources/magic-rules/#R61513
    #[inline]
    pub(super) fn offer_prevented(&self, game: &mut Game<'_, L>) -> Result<(), Full> {
        if self.to_players.is_empty() {
            return Ok(());
        }
        layers::refresh(game.state, game.table, game.sink)?;
        for &(player, _, amount) in &self.to_players {
            crate::stack::trigger::damage_prevented(game.state, game.table, player, amount)?;
        }
        Ok(())
    }
}
