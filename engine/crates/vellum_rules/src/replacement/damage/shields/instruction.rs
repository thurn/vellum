//! The prevention instructions within an ability's effect, each of which has a number that its
//! shields keep.
//!
//! Implements: none. The parent module matches shields.

use std::cell::Cell;
use vellum_card::{CounterEffect, DamageInstruction, TurnEffect};

use crate::card::{Ability, Behavior, Effect};

/// The number of a prevention instruction that is not among those of its ability
/// ([`number_of`]). No instruction has it, so a filter read for it is none.
const UNLISTED: u8 = u8::MAX;

/// The instructions of `ability`, then those of each of its modes: where the prevention
/// instructions that [`number_of`] and [`instruction_at`] count are found.
fn bodies(ability: &'static Ability) -> impl Iterator<Item = &'static Effect> {
    let body = match ability.body() {
        Behavior::Data(effect) => Some(effect),
        Behavior::Custom(_) => None,
    };
    let modes = ability.modes().map_or(&[][..], |modes| modes.modes);
    body.into_iter().chain(modes.iter().map(|mode| mode.effect))
}

/// Which prevention instruction of `ability` `made` is, for a shield to keep
/// ([`crate::state::FilterAt::instruction`]). Two equal instructions share the first one's
/// number, because the same filters are read from either.
pub(crate) fn number_of(ability: &'static Ability, made: &Effect) -> u8 {
    let passed = Cell::new(0);
    let visit = |instruction: &'static Effect| {
        let at = passed.replace(passed.get() + 1);
        same(instruction, made).then_some(at)
    };
    (bodies(ability).find_map(|body| find_prevention(body, &visit))).unwrap_or(UNLISTED)
}

/// Whether two prevention instructions are written alike.
fn same(one: &Effect, other: &Effect) -> bool {
    let fields = |effect: &Effect| {
        if let Effect::Damage(DamageInstruction::PreventDamage {
            to,
            prevention,
            from,
            side,
            combat_only,
            then,
        }) = *effect
        {
            Some((to, prevention, from, side, combat_only, then))
        } else {
            None
        }
    };
    fields(one) == fields(other)
}

/// The prevention instruction of `ability` that [`number_of`] gives the number `number`.
pub(super) fn instruction_at(ability: &'static Ability, number: u8) -> Option<&'static Effect> {
    let left = Cell::new(number);
    let visit = |instruction: &'static Effect| match left.get().checked_sub(1) {
        Some(fewer) => {
            left.set(fewer);
            None
        }
        None => Some(instruction),
    };
    bodies(ability).find_map(|body| find_prevention(body, &visit))
}

/// The first answer `visit` gives for a prevention instruction of `effect`, asked in the order they
/// are written.
fn find_prevention<T>(
    effect: &'static Effect,
    visit: &dyn Fn(&'static Effect) -> Option<T>,
) -> Option<T> {
    let find = |effect| find_prevention(effect, visit);
    match *effect {
        Effect::Damage(DamageInstruction::PreventDamage { .. }) => visit(effect),
        Effect::Sequence(effects) | Effect::OneOf(effects) => effects.iter().find_map(find),
        Effect::Throw(throw) => throw.hit.iter().find_map(find),
        Effect::Choice(vellum_card::ChoiceEffect::RollGroup(vellum_card::GroupRoll {
            then,
            ..
        })) => then.iter().find_map(find),
        Effect::RollDie(vellum_card::Roll {
            zero_or_less,
            results,
            ..
        }) => zero_or_less
            .iter()
            .chain(results.iter().flat_map(|row| row.effect))
            .find_map(find),
        Effect::Choice(vellum_card::ChoiceEffect::ResultTable(results)) => {
            (results.iter().flat_map(|row| row.effect)).find_map(find)
        }
        Effect::Choice(vellum_card::ChoiceEffect::ClaimPrize(prize)) => find(prize),
        Effect::Choice(vellum_card::ChoiceEffect::FlipCoinsRange(flips)) => {
            flips.outcomes().into_iter().find_map(find)
        }
        Effect::Choice(vellum_card::ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => find(both_heads).or_else(|| find(both_tails)),
        Effect::Choice(vellum_card::ChoiceEffect::FlipForOpponents { won, lost }) => {
            find(won).or_else(|| find(lost))
        }
        Effect::Choice(vellum_card::ChoiceEffect::AssignPair { first, other }) => {
            find(first).or_else(|| find(other))
        }
        Effect::Choice(vellum_card::ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
            rewards.into_iter().find_map(find)
        }
        Effect::Choice(choice) if let Some(effects) = choice.after_collected() => {
            effects.iter().find_map(find)
        }
        Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => {
            outcomes.into_iter().find_map(find)
        }
        Effect::If {
            then, otherwise, ..
        } => find(then).or_else(|| otherwise.and_then(find)),
        Effect::May { effect, .. }
        | Effect::Unless { effect, .. }
        | Effect::UnlessAny { effect, .. }
        | Effect::EachMayPay {
            then_unpaid: effect,
            ..
        }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::ForEachObject { effect, .. }
        | Effect::ForEachTarget { effect, .. }
        | Effect::ForEachColor(effect)
        | Effect::WithSavedCount(_, effect)
        | Effect::Choice(
            vellum_card::ChoiceEffect::Vote { then: effect, .. }
            | vellum_card::ChoiceEffect::SecretVote { then: effect, .. }
            | vellum_card::ChoiceEffect::VoteForCards { then: effect, .. }
            | vellum_card::ChoiceEffect::SecretVoteForPlayers { then: effect }
            | vellum_card::ChoiceEffect::SecretVoteForCreatures { then: effect, .. }
            | vellum_card::ChoiceEffect::ForEachVote { then: effect, .. }
            | vellum_card::ChoiceEffect::JoinMana { then: effect }
            | vellum_card::ChoiceEffect::ModifyInChosenOrder { then: effect, .. }
            | vellum_card::ChoiceEffect::WithOpponent { then: effect, .. },
        )
        | Effect::ReplaceNextDraw {
            instead: effect, ..
        } => find(effect),
        Effect::Repeat { body, stop, .. } => find(body).or_else(|| stop.action().and_then(find)),
        Effect::Discover { then, .. } => then.and_then(find),
        Effect::Choose { .. }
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
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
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
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Manifest(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::DealDamage { .. }
        | Effect::Damage(
            DamageInstruction::DealDamageToEach { .. }
            | DamageInstruction::DealDamageExcess { .. }
            | DamageInstruction::DealDamageUnpreventable { .. }
            | DamageInstruction::DealDamageUnstoppable { .. }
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
        | Effect::NoteLifeTotal(_)
        | Effect::LinkPlayer(_)
        | Effect::ForLinkedPlayer(_)
        | Effect::OwnersPut(_)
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
        | Effect::EquipPlaneswalker(_)
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ReplaceUntil { .. }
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
        | Effect::RollAgain => None,
    }
}
