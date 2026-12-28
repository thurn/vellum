//! Whether an instruction acts on all its targets or players simultaneously.
//!
//! Implements: CR 608.2f

use vellum_card::{ChoiceEffect, Effect};

/// Whether what `effect` does to every player and object it names is one event of the
/// rules ([CR 608.2f](https://yawgatog.com/resources/magic-rules/#R6082f)): "Some spells and
/// abilities include actions taken on multiple players and/or objects. In most cases, each such
/// action is processed simultaneously. If the action can't be processed simultaneously, it's
/// instead processed considering each affected player or object individually."
///
/// Searches, shuffles and casting a spell take separate steps, but a move of several cards can be
/// one event (`event::move_batch`). See [CR 121.2](https://yawgatog.com/resources/magic-rules/#R1212):
/// "Cards may only be drawn one at a time." A recording sink or a tap or excess trigger reads this.
#[cold]
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match over the instructions"
)]
pub(super) fn at_once(effect: &Effect) -> bool {
    if let Effect::Bring(bring) = effect {
        return bring.acts_at_once();
    }
    matches!(
        effect,
        Effect::Destroy { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::PhaseOutUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepAndSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::ReturnFlipped(_)
            | Effect::BecomeBlocked(_)
            | Effect::Choice(ChoiceEffect::ReturnEitherFace(_))
            | Effect::PutOntoBattlefield(_)
            | Effect::Assimilate(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::Shuffle { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::DealDamage { .. }
            | Effect::DealDamageExcess { .. }
            | Effect::DealDamageUnpreventable { .. }
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::DealDamageByEach { .. }
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateCopies { .. }
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::DistributeCounters { .. }
            | Effect::DistributeCountersBy { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPay { .. }
            | Effect::RemoveCounters { .. }
            | Effect::RemovePlayerCounters { .. }
            | Effect::RemoveAllCounters(_)
            | Effect::RemoveAllCountersFrom(_)
            | Effect::DoubleCounters { .. }
            | Effect::MoveCounter { .. }
            | Effect::MoveOneOfEachMissingCounter { .. }
            | Effect::MoveSomeCounters { .. }
            | Effect::PutCountersOf { .. }
            | Effect::AddCountersToBoth { .. }
            | Effect::AddCounterKinds { .. }
            | Effect::AddRandomMissingCounter { .. }
            | Effect::PutOneOfEachTriggeredCounterKind(_)
            | Effect::AddCountersUpTo { .. }
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::ChangeSpeed { .. }
            | Effect::AddMana { .. }
            | Effect::AddManaOfKind { .. }
            | Effect::AddManaKept { .. }
            | Effect::AddManaKeptRestricted { .. }
            | Effect::AddManaInAnyCombination { .. }
            | Effect::AddRestrictedManaInAnyCombination { .. }
            | Effect::AddManaInAnyCombinationOf(_)
            | Effect::AddManaKeptInColors(_)
            | Effect::AddManaOfOneColor { .. }
            | Effect::AddManaTwoColors(_)
            | Effect::AddProduct { .. }
            | Effect::Untap(_)
            | Effect::UntapUpTo { .. }
            | Effect::WinGame(_)
            | Effect::LoseGame(_)
            | Effect::RollAgain
    )
}
