//! Whether an instruction removes or counters what a target chose.

use super::{Effect, Objects};
use crate::index::SpecIx;
use crate::target::Takes;
use crate::{CounterEffect, DamageInstruction, TurnEffect};

impl Effect {
    /// Whether this takes what was chosen for the `target`th instance of the word "target"
    /// from where it is in the way `how` names, whatever else it does and whatever it asks
    /// first: a removal destroys, exiles, sacrifices or returns it, or puts it into a
    /// library, and a counter counters it. A player is told as they choose the target
    /// ([`crate::Ability::takes_target`]).
    pub const fn takes(&self, target: SpecIx, how: Takes) -> bool {
        match *self {
            Effect::Destroy { objects, .. }
            | Effect::Exile(objects)
            | Effect::Airbend(objects)
            | Effect::ExileUntilThisLeaves(objects)
            | Effect::Bring(
                super::Bring::ExileUntilLeaves { objects, .. }
                | super::Bring::ExileNoting(objects)
                | super::Bring::IntoCommandZone(objects),
            )
            | Effect::OnStack(super::StackEffect::ExileRemembered { spell: objects, .. })
            | Effect::ExileLinked(objects)
            | Effect::Sacrifice(objects)
            | Effect::ReturnToHand(objects)
            | Effect::Keyword(&super::KeywordEffect::DestroyThenDamageByPower {
                objects, ..
            })
            | Effect::PutIntoGraveyard(objects)
            | Effect::PutIntoLibrary { objects, .. } => {
                matches!(how, Takes::Removal) && is_target(objects, target)
            }
            Effect::Counter(objects)
            | Effect::OnStack(
                super::StackEffect::CounterThenMayCopy { spell: objects, .. }
                | super::StackEffect::CounterToLibraryEnd(objects)
                | super::StackEffect::CounterToLibraryBottom(objects)
                | super::StackEffect::CounterOntoBattlefield(objects, _),
            )
            | Effect::CounterInto {
                spells: objects, ..
            } => matches!(how, Takes::Counter) && is_target(objects, target),
            Effect::Throw(throw) => Effect::Sequence(throw.hit).takes(target, how),
            Effect::Choice(super::ChoiceEffect::RollGroup(super::GroupRoll { then, .. })) => {
                Effect::Sequence(then).takes(target, how)
            }
            Effect::Sequence(effects) | Effect::OneOf(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if effects[i].takes(target, how) {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Effect::RollDie(crate::Roll {
                zero_or_less,
                results,
                ..
            }) => {
                Effect::Sequence(zero_or_less).takes(target, how)
                    || a_row_takes(results, target, how)
            }
            Effect::Choice(super::ChoiceEffect::ResultTable(results)) => {
                a_row_takes(results, target, how)
            }
            Effect::Choice(super::ChoiceEffect::ClaimPrize(prize)) => prize.takes(target, how),
            Effect::Choice(super::ChoiceEffect::FlipCoinsRange(flips)) => {
                let [won, lost, all] = flips.outcomes();
                won.takes(target, how) || lost.takes(target, how) || all.takes(target, how)
            }
            Effect::Choice(super::ChoiceEffect::FlipPair {
                both_heads,
                both_tails,
            }) => both_heads.takes(target, how) || both_tails.takes(target, how),
            Effect::Choice(super::ChoiceEffect::FlipForOpponents { won, lost }) => {
                won.takes(target, how) || lost.takes(target, how)
            }
            Effect::Choice(super::ChoiceEffect::AssignPair { first, other }) => {
                first.takes(target, how) || other.takes(target, how)
            }
            Effect::Choice(super::ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
                let [one, two, three] = rewards;
                one.takes(target, how) || two.takes(target, how) || three.takes(target, how)
            }
            Effect::Choice(choice) if let Some(effects) = choice.after_collected() => {
                Effect::Sequence(effects).takes(target, how)
            }
            Effect::Choice(choice) if let Some([one, two, three]) = choice.after_reveal() => {
                one.takes(target, how) || two.takes(target, how) || three.takes(target, how)
            }
            Effect::If {
                then, otherwise, ..
            } => {
                then.takes(target, how)
                    || match otherwise {
                        Some(otherwise) => otherwise.takes(target, how),
                        None => false,
                    }
            }
            Effect::May { effect, .. }
            | Effect::Unless { effect, .. }
            | Effect::UnlessAny { effect, .. }
            | Effect::EachMayPay {
                then_unpaid: effect,
                ..
            }
            | Effect::ForEachPlayer { effect, .. }
            | Effect::ForLinkedPlayer(effect)
            | Effect::OwnersPut(effect)
            | Effect::ForEachObject { effect, .. }
            | Effect::ForEachTarget { effect, .. }
            | Effect::ForEachColor(effect)
            | Effect::WithSavedCount(_, effect)
            | Effect::Choice(
                super::ChoiceEffect::Vote { then: effect, .. }
                | super::ChoiceEffect::SecretVote { then: effect, .. }
                | super::ChoiceEffect::VoteForCards { then: effect, .. }
                | super::ChoiceEffect::SecretVoteForPlayers { then: effect }
                | super::ChoiceEffect::SecretVoteForCreatures { then: effect, .. }
                | super::ChoiceEffect::ForEachVote { then: effect, .. }
                | super::ChoiceEffect::JoinMana { then: effect }
                | super::ChoiceEffect::ModifyInChosenOrder { then: effect, .. }
                | super::ChoiceEffect::WithOpponent { then: effect, .. },
            )
            | Effect::ReplaceNextDraw {
                instead: effect, ..
            } => effect.takes(target, how),
            Effect::Repeat { body, stop, .. } => {
                body.takes(target, how)
                    || match stop.action() {
                        Some(action) => action.takes(target, how),
                        None => false,
                    }
            }
            Effect::Discover { then, .. } => match then {
                Some(then) => then.takes(target, how),
                None => false,
            },
            Effect::Attach { .. }
            | Effect::AttachToPlayer { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::Mutate(_)
            | Effect::CopySpell { .. }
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
            | Effect::Damage(
                DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. }
                | DamageInstruction::PreventDamage { .. }
                | DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. },
            )
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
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
            | Effect::Earthbend { .. }
            | Effect::Assimilate(_)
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
            | Effect::Modify { .. }
            | Effect::ModifyByChoice(_)
            | Effect::ChangeText { .. }
            | Effect::Explore(_)
            | Effect::Keyword(_)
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
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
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
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::DealDamage { .. }
            | Effect::ChangeRule { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ChangeMana { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::Turn(
                TurnEffect::WinGame(_)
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
                | TurnEffect::ReverseTurnOrder
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::RollAgain => false,
        }
    }
}

/// Whether `objects` is what was chosen for the `target`th instance of the word "target".
const fn is_target(objects: Objects, target: SpecIx) -> bool {
    matches!(objects, Objects::Target(n) if n.get() == target.get())
}

/// Whether a row of a results table takes the target ([`Effect::takes`]).
const fn a_row_takes(results: &'static [super::DieResult], target: SpecIx, how: Takes) -> bool {
    let mut row = 0;
    while row < results.len() {
        if Effect::Sequence(results[row].effect).takes(target, how) {
            return true;
        }
        row += 1;
    }
    false
}
