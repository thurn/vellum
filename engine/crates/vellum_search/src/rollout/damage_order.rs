//! The rollout policy's answer to the affected player's choice of which modifier of damage
//! applies next ([`Purpose::Replace`] among a prevention shield, a multiplier such as Furnace
//! of Rath's, an addition such as Torbran, Thane of Red Fell's and a minimum such as Ojer Axonil,
//! Deepest Might's).
//!
//! A pick among objects is scored by their value, which says nothing of the damage each order
//! deals. The policy takes the order that deals the least damage to the deciding player or
//! their permanent, which it can tell from the kinds of modifier alone: a shield's card first,
//! then a multiplier, then an addition, then a minimum. Preventing before multiplying never deals
//! more
//! (`(a - s) * n <= a * n - s`), nor before adding, and multiplying before adding never deals
//! more (`a * n + k <= (a + k) * n`). Raising the damage to a minimum last never deals more than
//! multiplying or adding after it (`max(a * n, m) <= max(a, m) * n`). An ability that prevents all
//! but some of the damage leaves the least after everything that makes it more, and before a
//! shield, which then has less to prevent. One that has a source deal no more than some amount is
//! placed there too. An effect that sets the damage to one amount is placed
//! the same way. The policy reads only the objects
//! offered, which are public.
//!
//! [`Purpose::Replace`]: vellum_engine::card::Purpose::Replace

use vellum_engine::card::{Ability, AbilityKind, Purpose, Replaced, Rewrite};
use vellum_engine::{Choice, Decision, Layout, Opt};

use super::Pick;
use super::policy::Policy;

impl<L: Layout> Policy<'_, L> {
    /// Whether `d` asks which modifier of damage applies next: a replacement choice among
    /// objects, one of them a permanent whose static ability multiplies, adds to or raises damage.
    pub(super) fn orders_damage(&self, d: &Decision<L>) -> bool {
        d.prompt.purpose == Purpose::Replace
            && (0..d.len()).filter_map(|i| u16::try_from(i).ok()).any(|i| {
                matches!(d.candidates.option(Choice(i)),
                    Some(Opt::Object(slot)) if self.damage_change(slot).is_some())
            })
    }

    /// The answer to a choice [`Policy::orders_damage`] holds of: the least damage.
    pub(super) fn damage_order(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let leaves_some = (0..d.len()).map(Choice::at).any(|c| {
            matches!(d.candidates.option(c), Some(Opt::Object(slot))
                if matches!(self.damage_change(slot), Some(Rewrite::PreventAllBut(_) | Rewrite::AtMost(_) | Rewrite::SetDamage(_))))
        });
        pick.choose_fixed(d, |c| {
            // A player stands for a shield or a redirection that has the damage dealt to them,
            // where its card stands for another effect too, and `Opt::Done` stands for the
            // permanent's own shield counter or protection where the permanent stands for an
            // ability. Each is ordered as a plain prevention would be.
            let change = match c.option() {
                Some(Opt::Player(_) | Opt::Done) => None,
                _ => self.damage_change(c.object()?),
            };
            Some(match change {
                // A permanent that counts what it prevents gets the most counters, or the
                // largest trigger, last.
                Some(
                    Rewrite::PreventAndAddCounters(_)
                    | Rewrite::PreventAndTrigger(_)
                    | Rewrite::PreventAndGainLife
                    | Rewrite::PreventAndAddCountersToDamaged(_),
                ) => -2,
                // It destroys the permanent, unless something before it leaves no damage.
                Some(Rewrite::DestroyInsteadOnce) => -5,
                Some(Rewrite::AtLeast(_)) => -1,
                Some(Rewrite::PreventAllBut(_) | Rewrite::AtMost(_) | Rewrite::SetDamage(_)) => -3,
                None if leaves_some => -4,
                None => 3,
                // It deals nothing, but has the player mill what a shield did not prevent.
                // Or it takes counters that a shield would spare, or puts one.
                Some(
                    Rewrite::PreventAndMill(_)
                    | Rewrite::PreventAndMillTimes { .. }
                    | Rewrite::InsteadDamagedPlayerMills
                    | Rewrite::InsteadDamagedPlayerExiles
                    | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                    | Rewrite::PreventAndPutCounter(_)
                    | Rewrite::PreventAndRemoveOneCounter(_)
                    | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                    | Rewrite::PreventAndRemoveCounters(..)
                    | Rewrite::PreventAndRemoveUpTo(_)
| Rewrite::PreventOnePerCounterRemoved(_)
                    | Rewrite::PreventRemoveAndCreateTokens(..)
                    | Rewrite::PreventRemoveAndDistribute { .. }
                    // Or it puts a counter for each damage a shield left, which a multiplier or
                    // an addition before it would make more.
                    | Rewrite::AsCounters(_)
                    | Rewrite::AsCountersOnThis(_)
                    | Rewrite::RemoveCountersInstead(_)
                    // Or it leaves half of what is there, so a multiplier after it has less to
                    // multiply, or exiles cards as one that mills does.
                    | Rewrite::PreventHalfRoundedUp
                    | Rewrite::HalveRoundedDown
                    | Rewrite::PreventAndExileTop
                    | Rewrite::ExileGraveyardOrLose
                    | Rewrite::PreventAndExileFromGraveyard
                    // Or it has the source's controller, most often an opponent, draw what a shield
                    // did not prevent, before a multiplier would make it more.
                    | Rewrite::PreventAndSourceControllerDraws
                    // Or it takes some off, which leaves less before a multiplier than after.
                    | Rewrite::Minus(_)
                    // Or it gives the permanent to an opponent, which a shield would spare.
                    | Rewrite::PreventAndGiveToOpponent
                    // Or it gives the opponent tokens for what a shield left.
                    | Rewrite::PreventAndCreateTokens(_)
                    // Or it has the owner shuffle the creature away, which a shield would spare.
                    | Rewrite::PreventAndShuffleIntoLibrary
                    // Or it has the permanent's controller sacrifice for what a shield left.
                    | Rewrite::InsteadSacrificePermanents,
                ) => 2,
                // It deals nothing, and the player draws.
                Some(Rewrite::PreventAndBothDrawHalf) => 4,
                // The source's controller is dealt what is there now, before anything prevents it.
                Some(Rewrite::AlsoDealtToController) => 5,
                Some(Rewrite::Multiply(_) | Rewrite::MultiplyNext { .. }) => 1,
                Some(_) => 0,
            })
        })
    }

    /// The rewrite of the first static ability of the object in `slot` that multiplies or
    /// adds to damage ([`Replaced::Damage`]), if it has one, or else of the first activated
    /// or triggered ability that does so for a while ([`vellum_engine::card::Effect::ReplaceDamage`]).
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the static abilities of a permanent's face as it shows"
    )]
    fn damage_change(&self, slot: L::Slot) -> Option<Rewrite> {
        let card = self.obs.card(slot)?;
        let face = self.t.def(card).face(self.obs.object(slot).face());
        // A permanent of the policy's own that halves what it is dealt may also double what
        // others are dealt, and the choice asked about damage to it is the halving.
        let halves = (self.obs.controller(slot) == self.me)
            .then(|| {
                (face.abilities.iter())
                    .filter_map(Ability::replacement)
                    .map(|r| r.rewrite)
                    .find(|r| *r == Rewrite::PreventHalfRoundedUp)
            })
            .flatten();
        if halves.is_some() {
            return halves;
        }
        face.abilities
            .iter()
            .filter(|a| a.kind() == AbilityKind::Replacement)
            .filter_map(Ability::replacement)
            .find_map(|r| match (r.replaces, r.rewrite) {
                (
                    Replaced::Damage(_),
                    rewrite @ (Rewrite::Multiply(_)
                    | Rewrite::PlusAmount(_)
                    | Rewrite::Plus(_)
                    | Rewrite::Minus(_)
                    | Rewrite::OneThenChangeRule
                    | Rewrite::AtLeast(_)
                    | Rewrite::AsCounters(_)
                    | Rewrite::AsCountersOnThis(_)
                    | Rewrite::PreventAllBut(_)
                    | Rewrite::AtMost(_)
                    | Rewrite::PreventAndMill(_)
                    | Rewrite::PreventAndMillTimes { .. }
                    | Rewrite::InsteadDamagedPlayerMills
                    | Rewrite::InsteadDamagedPlayerExiles
                    | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                    | Rewrite::PreventAndBothDrawHalf
                    | Rewrite::PreventHalfRoundedUp
                    | Rewrite::HalveRoundedDown
                    | Rewrite::PreventAndExileTop
                    | Rewrite::ExileGraveyardOrLose
                    | Rewrite::PreventAndExileFromGraveyard
                    | Rewrite::PreventAndGainLife
                    | Rewrite::PreventAndAddCountersToDamaged(_)
                    | Rewrite::PreventAndCreateTokens(_)
                    | Rewrite::PreventAndShuffleIntoLibrary
                    | Rewrite::PreventAndPutCounter(_)),
                )
                | (
                    Replaced::DamageTo(_) | Replaced::DamageToThis,
                    rewrite @ Rewrite::PreventAndPutCounter(_),
                )
                | (
                    Replaced::DamageToThis,
                    rewrite @ (Rewrite::PreventAndAddCounters(_)
                    | Rewrite::PreventAndRemoveOneCounter(_)
                    | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                    | Rewrite::PreventAndRemoveCounters(..)
                    | Rewrite::PreventAndRemoveUpTo(_)
| Rewrite::PreventOnePerCounterRemoved(_)
                    | Rewrite::PreventRemoveAndCreateTokens(..)
                    | Rewrite::PreventRemoveAndDistribute { .. }
                    | Rewrite::PreventAndTrigger(_)
                    | Rewrite::PreventAndSourceControllerDraws
                    | Rewrite::PreventAndGiveToOpponent
                    | Rewrite::InsteadSacrificePermanents),
                )
                | (
                    Replaced::NoncombatDamageToThis,
                    rewrite @ Rewrite::PreventAndAddCounters(_),
                ) => Some(rewrite),
                _ => None,
            })
            // An effect that an activated or triggered ability of the object started, for this turn, or
            // a spell that sets or multiplies the damage or has as much dealt back, whose card is shown.
            .or_else(|| {
                (face.abilities.iter())
                    .filter(|a| matches!(a.kind(), AbilityKind::Activated | AbilityKind::Triggered))
                    .find_map(|a| a.damage_change_at(0))
                    .map(|(_, rewrite)| rewrite)
            })
            .or_else(|| {
                (face.abilities.iter())
                    .filter(|a| a.kind() == AbilityKind::Spell)
                    .find_map(|a| a.damage_change_at(0))
                    .map(|(_, rewrite)| rewrite)
                    .filter(|rewrite| {
                        matches!(
                            rewrite,
                            Rewrite::SetDamage(_)
                                | Rewrite::AlsoDealtToController
                                | Rewrite::Multiply(_)
                        )
                    })
            })
    }
}
