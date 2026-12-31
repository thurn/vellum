//! What the instruction before did to [`Objects::Those`], and what may still be asked of them.

use super::{Checked, Malformed};
use crate::effect::{Condition, Effect, Objects};
use crate::filter::Filter;

/// What an instruction did to the objects that [`Objects::Those`] names after it.
#[derive(Clone, Copy)]
pub(super) enum Those {
    Sacrificed,
    /// What a player chose, which has not moved.
    Chosen,
    /// What was moved off the battlefield, other than by a sacrifice.
    Left,
    /// Anything else, or nothing yet.
    Other,
}

impl Those {
    /// After `effect`. What a branch of a condition in it did is not followed.
    pub(super) const fn after(effect: &Effect) -> Those {
        if let Effect::May { effect, .. } = effect {
            Those::after(effect)
        } else if let Effect::Sequence([.., last]) = effect {
            Those::after(last)
        } else if matches!(
            effect,
            Effect::Sacrifice(_)
                | Effect::SacrificeChosen { .. }
                | Effect::Choice(crate::ChoiceEffect::SeparatePermanentsRandom { .. })
        ) {
            Those::Sacrificed
        } else if matches!(
            effect,
            Effect::Choose { .. }
                | Effect::Choice(
                    crate::ChoiceEffect::GuessChosenManaValue { .. }
                        | crate::ChoiceEffect::GuessAbove { .. }
                        | crate::ChoiceEffect::ChooseUntilUnpaid { .. }
                )
        ) {
            Those::Chosen
        } else if matches!(
            effect,
            Effect::Counter(_)
                | Effect::CounterInto { .. }
                | Effect::OnStack(
                    crate::StackEffect::CounterThenMayCopy { .. }
                        | crate::StackEffect::CounterToLibraryEnd(_)
                        | crate::StackEffect::CounterToLibraryBottom(_)
                        | crate::StackEffect::CounterOntoBattlefield(..)
                        | crate::StackEffect::CounterOpposingEntries
                        | crate::StackEffect::ExileRemembered { .. }
                )
                | Effect::Destroy { .. }
                | Effect::Keyword(crate::KeywordEffect::DestroyThenDamageByPower { .. })
                | Effect::Exile(_)
                | Effect::Airbend(_)
                | Effect::DiscardCards(_)
                | Effect::ExileUntilThisLeaves(_)
                | Effect::Bring(
                    crate::Bring::ExileUntilLeaves { .. }
                        | crate::Bring::ExileNoting(_)
                        | crate::Bring::IntoCommandZone(_)
                )
                | Effect::ExileLinked(_)
                | Effect::ReturnToHand(_)
                | Effect::PutIntoGraveyard(_)
                | Effect::PutIntoLibrary { .. }
                | Effect::ShuffleInto { .. }
                | Effect::ShuffleTogether { .. }
        ) {
            Those::Left
        } else {
            Those::Other
        }
    }
}

/// Whether `objects` names any of [`Objects::Those`].
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these references are those"
)]
const fn names_those(objects: &Objects) -> bool {
    match objects {
        Objects::Those | Objects::LastOfThose | Objects::GotCounters => true,
        Objects::Matching(objects, _) => names_those(objects),
        Objects::And(one, other) => names_those(one) || names_those(other),
        _ => false,
    }
}

/// Whether `filter` asks for a status that only a permanent has.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these filters ask a status"
)]
const fn asks_status(filter: &Filter) -> bool {
    match filter {
        Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::Unblocked
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::Saddled
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Goaded
        | Filter::Renowned => true,
        Filter::Not(filter) => asks_status(filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            let mut i = 0;
            while i < filters.len() {
                if asks_status(&filters[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        _ => false,
    }
}

impl super::Scope<'_> {
    /// Refuses asking a status of [`Objects::Those`] once they have left the battlefield:
    /// "An object that moves from one zone to another becomes a new object with no memory of,
    /// or relation to, its previous existence" ([CR 400.7]), so the answer is always no.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only these conditions ask a status"
    )]
    pub(super) const fn status_of_those(self, condition: &Condition) -> Checked {
        if !matches!(self.those, Those::Left | Those::Sacrificed) {
            return Ok(());
        }
        let asked = match condition {
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => {
                names_those(objects) && asks_status(filter)
            }
            Condition::Monstrous(objects)
            | Condition::AttackingBattle(objects)
            | Condition::AttackingAlone(objects)
            | Condition::AttackingThatPlayerAlone(objects)
            | Condition::FoughtAlone(objects)
            | Condition::Sacrificed(objects)
            | Condition::AttackedAlongside(objects, _)
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::DealtCombatDamageToCreatureThisTurn(objects)
            | Condition::DamagedAnotherCreatureThisTurn(objects)
            | Condition::FoughtThisTurn(objects)
            | Condition::ReceivedExcessThisTurn(objects)
            | Condition::Paired(objects)
            | Condition::PairedWithSoulbond(objects)
            | Condition::Renowned(objects) => names_those(objects),
            _ => false,
        };
        if asked {
            Err(Malformed::LastKnown)
        } else {
            Ok(())
        }
    }
}
