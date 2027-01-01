//! The kind of counter an [`Effect`] places.

use crate::counter::CounterKind;
use crate::effect::Effect;
use crate::{CounterEffect, DamageInstruction, TurnEffect};

impl Effect {
    /// The kind of counter this instruction itself places on an object or player, if any, but
    /// for those a permanent enters with (`arrival_counters`).
    /// Exhaustive so every new [`Effect`] variant must be classified.
    pub fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            Effect::Keyword(keyword) => keyword.placed_counter(),
            Effect::AddCounters { kind, .. }
            | Effect::Counters(
                CounterEffect::DistributeCounters { kind, .. }
                | CounterEffect::DistributeCountersBy { kind, .. }
                | CounterEffect::AddCountersUpTo { kind, .. }
                | CounterEffect::AddCountersBy { kind, .. }
                | CounterEffect::AddCountersToBoth { kind, .. }
                | CounterEffect::EntersWithAdditional { kind, .. },
            )
            | Effect::AddPlayerCounters { kind, .. }
            | Effect::Choice(
                crate::ChoiceEffect::Counters(
                    crate::CounterChoice::PutUpTo { kind, .. }
                    | crate::CounterChoice::PutOrRemoveCounter { kind, .. },
                )
                | crate::ChoiceEffect::Joint(crate::JointChoice::CountersOnChosen { kind, .. }),
            )
            | Effect::Search {
                found:
                    crate::Found::TappedWithCounters { kind, .. }
                    | crate::Found::OntoBattlefieldWithCounted { kind, .. }
                    | crate::Found::OntoBattlefieldWithCounters { kind, .. },
                ..
            }
            | Effect::SearchZones {
                found: crate::Found::OntoBattlefieldWithCounted { kind, .. },
                ..
            }
            | Effect::Damage(DamageInstruction::PreventDamage {
                prevention:
                    crate::Prevention::AllThen(
                        crate::Follow::Counters(kind) | crate::Follow::CountersOfDamage(kind),
                    ),
                ..
            }) => Some(*kind),
            Effect::Choice(crate::ChoiceEffect::Counters(crate::CounterChoice::TimeTravel(_))) => {
                Some(CounterKind::Time)
            }
            Effect::Dig { take, .. } => dig_placed_counters(take)[0],
            Effect::CreateTokensWithCounters(made) => Some(made.kind),
            Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::Monstrosity(_)
            | Effect::Adapt(_) => Some(CounterKind::PlusOne),
            Effect::Counters(CounterEffect::MoveCounter { kind, .. }) => *kind,
            Effect::ReturnTransformed { counters, .. } => counters.map(|(kind, _)| kind),
            // Doubling counters, and putting as many as another object has, only adds counters
            // of a kind already present; removing or paying counters places none.
            Effect::Counters(
                CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_)
                | CounterEffect::RemoveCounters { .. }
                | CounterEffect::RemovePlayerCounters { .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_)
                | CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::AddRandomMissingCounter { .. }
                | CounterEffect::AddCounterKinds { .. },
            )
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::Sequence(_)
            | Effect::RollDie(crate::Roll { .. })
            | Effect::RollAgain
            | Effect::Turn(
                TurnEffect::ReverseTurnOrder
                | TurnEffect::WinGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::LoseGame(_)
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::RestartGame { .. }
                | TurnEffect::EndTurn
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::OwnersPut(_)
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachTarget { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::SacrificeChosen { .. }
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(_)
            | Effect::Counter(_)
            | Effect::CounterInto { .. }
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::RegenerateThen(_)
            | Effect::RemoveAllDamage(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SwapTapped(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::AttachToPlayer { .. }
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::TurnFaceUp(_)
            | Effect::TurnFaceDown(_)
            | Effect::Doors { .. }
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::ExileUntil { .. }
            | Effect::Fateseal { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Draw { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DrawUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { .. }
            | Effect::ManifestDread(_)
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::Throw(_)
            | Effect::DealDamage { .. }
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. }
                | DamageInstruction::PreventDamage { .. }
                | DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. },
            )
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateSizedTokens(_)
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::Amass { .. }
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Mana(_)
            | Effect::Modify { .. }
            | Effect::ModifyByChoice(_)
            | Effect::ChangeText { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::LinkChosen
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::SacrificeAndReturn { .. }
            | Effect::ExchangeRulesText(..)
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::Attach { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeRule { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::ChangeMana { .. }
            | Effect::GrantCardAbility(_)
            | Effect::GainGraveyardCast { .. }
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_) => None,
        }
    }
}

/// The counter kinds placed on permanents entering via `PutTo::BattlefieldWithCounter` inside
/// an `Effect::Dig`'s `Taken`. Exhaustive so every new `Taken` variant must be classified.
pub(super) fn dig_placed_counters(take: &crate::Taken) -> [Option<CounterKind>; 2] {
    const fn of_put_to(to: crate::PutTo) -> Option<CounterKind> {
        match to {
            crate::PutTo::BattlefieldWithCounter(kind) => Some(kind),
            crate::PutTo::Hand { .. }
            | crate::PutTo::Battlefield { .. }
            | crate::PutTo::BattlefieldMayTransform
            | crate::PutTo::BattlefieldFaceDown(_)
            | crate::PutTo::Graveyard
            | crate::PutTo::Exile
            | crate::PutTo::LibraryBottom
            | crate::PutTo::BattlefieldOrHand { .. }
            | crate::PutTo::BattlefieldOrHandIf { .. }
            | crate::PutTo::MayEnterMatchingElseHand(_)
            | crate::PutTo::BattlefieldIfElseHand(_)
            | crate::PutTo::BattlefieldLandsTapped
            | crate::PutTo::LandsTappedElseHand
            | crate::PutTo::BattlefieldUnderYours { .. }
            | crate::PutTo::BattlefieldAttachedTo(_)
            | crate::PutTo::BattlefieldAttacking
            | crate::PutTo::CastFreeOrBottom
            | crate::PutTo::RevealOnTop => None,
        }
    }
    match take {
        crate::Taken::Choose(c)
        | crate::Taken::ChooseAmount(c, _)
        | crate::Taken::ChooseRevealed(c)
        | crate::Taken::ChooseLooked(c) => [of_put_to(c.to), None],
        crate::Taken::ChooseThen(a, b)
        | crate::Taken::ChooseThenRevealed(a, b)
        | crate::Taken::ChooseElse(a, b) => {
            let first = of_put_to(a.to);
            let second = of_put_to(b.to);
            if first.is_some() {
                [first, second]
            } else {
                [second, None]
            }
        }
        crate::Taken::ChooseTotal(c) => [of_put_to(c.to), None],
        crate::Taken::ChooseRevealedTotal { choice, .. } => [of_put_to(choice.to), None],
        crate::Taken::OneOfEachThenOne { first, others, .. } => {
            [of_put_to(*first), of_put_to(*others)]
        }
        crate::Taken::OneOfEach(_, to)
        | crate::Taken::RevealAllMatching { to, .. }
        | crate::Taken::RandomRevealed { to, .. } => [of_put_to(*to), None],
        crate::Taken::None
        | crate::Taken::PutIf { .. }
        | crate::Taken::IntoHand(_)
        | crate::Taken::MayTakeRevealed(_)
        | crate::Taken::MayCastFreeBelow(_)
        | crate::Taken::MayCastFree
        | crate::Taken::RevealMayCastBelowOrHand(_)
        | crate::Taken::ExileThenShare { .. }
        | crate::Taken::RevealMayCastFreeAtMost(_)
        | crate::Taken::OneOfEachType
        | crate::Taken::OneOfEachCastNoncreatureType
        | crate::Taken::ExiledOneOfEachType
        | crate::Taken::OneOfEachLooked(_)
        | crate::Taken::OneOfEachColorPair
        | crate::Taken::FaceDown(_)
        | crate::Taken::Alternate { .. }
        | crate::Taken::FaceDownPile { .. }
        | crate::Taken::RevealedPiles { .. }
        | crate::Taken::OneFromRevealedPileRestBottom { .. }
        | crate::Taken::SeparatedBy { .. }
        | crate::Taken::OpponentSeparatesPiles
        | crate::Taken::ExiledPiles { .. }
        | crate::Taken::SearchOneOfTwoPiles { .. }
        | crate::Taken::ExiledFaceDownPile { .. } => [None, None],
    }
}
