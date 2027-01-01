//! Whether an instruction acts on all its targets or players simultaneously.
//!
//! Implements: CR 608.2f

use vellum_card::{ChoiceEffect, CounterEffect, DamageInstruction, Effect, TurnEffect};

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
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::Keep(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::BecomeBlocked(_)
            | Effect::Choice(
                ChoiceEffect::ReturnEitherFace(_)
                    | ChoiceEffect::Joint(vellum_card::JointChoice::KeepColorByController)
            )
            | Effect::PutOntoBattlefield(_)
            | Effect::Assimilate(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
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
            | Effect::Damage(
                DamageInstruction::DealDamageExcess { .. }
                    | DamageInstruction::DealDamageUnpreventable { .. }
                    | DamageInstruction::DealDamageUnstoppable { .. }
                    | DamageInstruction::DealDamageSplit { .. }
                    | DamageInstruction::DamageTargetAndCreatures { .. }
                    | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                    | DamageInstruction::DealDamageFromExcess { .. }
                    | DamageInstruction::DealDamageFrom { .. }
                    | DamageInstruction::DealDamageToThemselves(_)
                    | DamageInstruction::DealDamageByEach { .. }
            )
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::Counters(
                CounterEffect::DistributeCounters { .. }
                    | CounterEffect::DistributeCountersBy { .. }
                    | CounterEffect::RemoveCounters { .. }
                    | CounterEffect::RemovePlayerCounters { .. }
                    | CounterEffect::RemoveAllCounters(_)
                    | CounterEffect::RemoveAllCountersFrom(_)
                    | CounterEffect::DoubleCounters { .. }
                    | CounterEffect::DoublePlayerCounters { .. }
                    | CounterEffect::MoveCounter { .. }
                    | CounterEffect::MoveOneOfEachMissingCounter { .. }
                    | CounterEffect::MoveSomeCounters { .. }
                    | CounterEffect::PutCountersOf { .. }
                    | CounterEffect::AddCountersToBoth { .. }
                    | CounterEffect::AddCounterKinds { .. }
                    | CounterEffect::AddRandomMissingCounter { .. }
                    | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                    | CounterEffect::PutTriggeredCounters(_)
                    | CounterEffect::AddCountersBy { .. }
                    | CounterEffect::AddCountersUpTo { .. }
            )
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPay { .. }
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::ChangeSpeed { .. }
            | Effect::Mana(_)
            | Effect::Untap(_)
            | Effect::UntapUpTo { .. }
            | Effect::SwapTapped(_)
            | Effect::Turn(TurnEffect::WinGame(_) | TurnEffect::DrawGame | TurnEffect::LoseGame(_))
            | Effect::RollAgain
    )
}
