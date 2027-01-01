//! The layer modifications an instruction starts.

use super::Effect;
use crate::continuous::Modification;
use crate::{CounterEffect, DamageInstruction, TurnEffect};

impl Effect {
    /// The layer modifications this instruction starts.
    pub const fn modifications(&self) -> &'static [Modification] {
        match *self {
            Effect::Modify { modifications, .. } => modifications,
            Effect::ModifyByChoice(by) => by.choices,
            Effect::Earthbend { .. } => crate::ability::EARTHBEND_BECOMES,
            Effect::Assimilate(_) => super::super::ASSIMILATE_CHANGES,
            Effect::Keyword(keyword) => keyword.modifications(),
            Effect::PutOntoBattlefield(onto) | Effect::PutOntoAttached { put: onto, .. } => {
                onto.changed
            }
            Effect::Sequence(_)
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
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SwapTapped(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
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
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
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
            | Effect::Dig { .. }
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
            | Effect::Amass { .. }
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
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::AddCounters { .. }
            | Effect::Counters(
                CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::AddRandomMissingCounter { .. }
                | CounterEffect::DistributeCounters { .. }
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
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_)
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. },
            )
            | Effect::AddPlayerCounters { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Mana(_)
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
            | Effect::AttachToPlayer { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeRule { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::ChangeMana { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_) => &[],
        }
    }
}
