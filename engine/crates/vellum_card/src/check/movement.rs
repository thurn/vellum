//! Tracks references that an earlier instruction in the resolution could have moved.

use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{CounterEffect, DamageInstruction, TurnEffect};
use crate::{PutOnto, TransformedAttached};

mod arrivals;
mod moved;
mod searches;

pub(super) use arrivals::{
    enters_changed, grants_listed, keeps_mana_too_long, misplaced_destination, misrestricted,
    outlasts_no_exile,
};
pub(super) use moved::{Moved, may_sacrifice};
pub(super) use searches::unsayable_search;

/// A private pick from a hidden zone: optional from a hand, library, or the caster's hand and
/// graveyard, or mandatory from a hand with no filter quality (since hand size is public).
pub(super) const fn hidden_choice(objects: Objects, optional: bool) -> bool {
    if !optional {
        return matches!(
            objects,
            Objects::InZoneOf {
                zone: Zone::Hand,
                filter: Filter::Any,
                ..
            }
        );
    }
    matches!(
        objects,
        Objects::InZoneOf {
            zone: Zone::Hand | Zone::Library,
            ..
        } | Objects::LookedAt
            | Objects::Matching(Objects::LookedAt, _)
            | Objects::And(
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::You,
                    ..
                },
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    ..
                },
            )
    )
}

/// The objects an instruction sets out to move from where they are, if it names them: a new object
/// once it has ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that
/// moves from one zone to another becomes a new object with no memory of, or relation to, its
/// previous existence."
pub(super) const fn moved_by(effect: &Effect) -> Option<&Objects> {
    match effect {
        Effect::OwnersPut(effect) => moved_by(effect),
        Effect::Counter(objects)
        | Effect::OnStack(
            crate::StackEffect::CounterThenMayCopy { spell: objects, .. }
            | crate::StackEffect::CounterToLibraryEnd(objects)
            | crate::StackEffect::CounterToLibraryBottom(objects)
            | crate::StackEffect::CounterOntoBattlefield(objects, _)
            | crate::StackEffect::ExileRemembered { spell: objects, .. }
            | crate::StackEffect::PutRemembered { card: objects, .. },
        )
        | Effect::CounterInto {
            spells: objects, ..
        }
        | Effect::Destroy { objects, .. }
        | Effect::Keyword(
            crate::KeywordEffect::DestroyThenDamageByPower { objects, .. }
            | crate::KeywordEffect::ReturnConverted(objects),
        )
        | Effect::Exile(objects)
        | Effect::Airbend(objects)
        | Effect::Assimilate(objects)
        | Effect::DiscardCards(objects)
        | Effect::ExileUntilThisLeaves(objects)
        | Effect::ExileLinked(objects)
        | Effect::Sacrifice(objects)
        | Effect::ReturnToHand(objects)
        | Effect::PutIntoGraveyard(objects)
        | Effect::ReturnToBattlefield(objects)
        | Effect::Choice(
            crate::ChoiceEffect::ReturnEitherFace(objects)
            | crate::ChoiceEffect::ReturnOneOf { among: objects, .. }
            | crate::ChoiceEffect::ReturnWithinPower { among: objects, .. },
        )
        | Effect::PutOntoBattlefield(PutOnto { objects, .. })
        | Effect::PutOntoAttached {
            put: PutOnto { objects, .. },
            ..
        }
        | Effect::ReturnTransformed { cards: objects, .. }
        | Effect::ReturnFlipped(objects)
        | Effect::ReturnWithLandsTapped(objects)
        | Effect::ReturnTransformedAttached(TransformedAttached { cards: objects, .. })
        | Effect::PutIntoLibrary { objects, .. }
        | Effect::Manifest(crate::Manifest { cards: objects, .. })
        | Effect::ShuffleInto { cards: objects, .. }
        | Effect::ShuffleTogether { cards: objects, .. } => Some(objects),
        Effect::Bring(bring) => bring.moves(),
        // Meld exiles this object, and an unpaid cumulative upkeep sacrifices it.
        Effect::Meld(_) | Effect::MeldAttacking(_) | Effect::CumulativeUpkeep => {
            Some(&Objects::This)
        }
        // Ward, unpaid, counters the spell or ability that targeted.
        Effect::OnStack(crate::StackEffect::Ward) => Some(&Objects::TriggeredOn),
        // None of these moves anything. A spell to be plotted moves only as it resolves.
        Effect::OnStack(
            crate::StackEffect::ChangeTargets { .. }
            | crate::StackEffect::GainControl { .. }
            | crate::StackEffect::GainsRebound(_)
            | crate::StackEffect::PlotAsResolves(_)
            | crate::StackEffect::ExileAndReturnAtEndStep(_)
            | crate::StackEffect::ExileOnResolveWith(..)
            | crate::StackEffect::SuspendAsResolves(..)
            | crate::StackEffect::MayExileLinkedAsResolves(_)
            | crate::StackEffect::CounterOpposingEntries
            | crate::StackEffect::CounterAbilities(_)
            | crate::StackEffect::RetargetAnyOthers
            | crate::StackEffect::RetargetByGreatestReveal { .. }
            | crate::StackEffect::DoubleX(_)
            | crate::StackEffect::SetX { .. }
            | crate::StackEffect::CounterOpponentsUnlessPaid(_)
            | crate::StackEffect::CopyTargeting { .. }
            | crate::StackEffect::CopyForEachLegal { .. }
            | crate::StackEffect::CopyForEachPermanentOrPlayer(_)
            | crate::StackEffect::CopyForPaidTargets(_)
            | crate::StackEffect::CopyForOtherOpponents
            | crate::StackEffect::CopyControlledExceptSelf
            | crate::StackEffect::ExileOtherSpellsAndCounterAbilities,
        )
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
        | Effect::Transform(_)
        | Effect::Flip(_)
        | Effect::BecomeBlocked(_)
        | Effect::TurnFaceUp(_)
        | Effect::TurnFaceDown(_)
        | Effect::Doors { .. }
        | Effect::Reveal(_)
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
        | Effect::LookAt { .. }
        | Effect::ChooseValue { .. }
        | Effect::Choice(_)
        | Effect::CopySpell { .. }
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
        | Effect::PutBack { .. }
        | Effect::PutAnyOnBottom { .. }
        | Effect::ExchangeZones(_)
        | Effect::Dig { .. }
        | Effect::ExileUntil { .. }
        | Effect::Fateseal { .. }
        | Effect::Wish { .. }
        | Effect::Search { .. }
        | Effect::SearchZones { .. }
        | Effect::Draw { .. }
        | Effect::Discard { .. }
        | Effect::DiscardUpTo { .. }
        | Effect::DrawUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::DiscardAnyNumberAtRandom { .. }
        | Effect::Mill { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Discover { .. }
        | Effect::Keyword(_)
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
        | Effect::Earthbend { .. }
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
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::Shuffle { .. }
        | Effect::ChangeSpeed { .. } => None,
    }
}

pub(super) use super::look_places::dig;
