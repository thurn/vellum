//! Whether an instruction helps or harms what a target chose, read from the card vocabulary.

use crate::{CounterEffect, DamageInstruction, TurnEffect};
mod counters;

use crate::ManaGain;
use acc::{ToneAcc, tone_if};
use counters::{counter_tone, pt_tone};

use super::{Effect, Objects, Players, Recipients};
use crate::counter::CounterKind;
use crate::index::SpecIx;
use crate::target::{TargetKind, TargetTone};

mod acc;
mod attached;
mod keyword;
mod modifications;
mod next_time;
mod prevention;
mod rule_change;
mod table;
mod targeted;
pub(crate) use attached::{attached_face_tone, attaches_this_to};
use keyword::keyword_tone;
use modifications::modifications_tone;
use rule_change::rule_change_tone;
use table::table_tone;
use targeted::{is_target_obj, is_target_player, is_target_recipient, last_of};

impl Effect {
    /// Whether it helps or harms the `target`th "target" (`kind`); `None` if mixed or unknown.
    pub fn target_tone(&self, target: SpecIx, kind: TargetKind) -> Option<TargetTone> {
        self.tone_acc(target, kind).finish()
    }

    fn tone_acc(&self, target: SpecIx, kind: TargetKind) -> ToneAcc {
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
            | Effect::PhaseOutUntilThisLeaves { objects, .. }
            | Effect::ExileLinked(objects)
            | Effect::Sacrifice(objects)
            | Effect::PutIntoGraveyard(objects)
            | Effect::PutIntoLibrary { objects, .. }
            | Effect::Tap(objects)
            | Effect::SkipNextUntap(objects)
            | Effect::Goad(objects)
            | Effect::Counter(objects)
            | Effect::OnStack(
                super::StackEffect::CounterThenMayCopy { spell: objects, .. }
                | super::StackEffect::CounterToLibraryEnd(objects)
                | super::StackEffect::CounterToLibraryBottom(objects)
                | super::StackEffect::CounterOntoBattlefield(objects, _)
                | super::StackEffect::ExileRemembered { spell: objects, .. },
            )
            | Effect::CounterInto {
                spells: objects, ..
            } => tone_if(is_target_obj(objects, target), TargetTone::Harmful),
            Effect::ReturnToHand(objects) | Effect::Assimilate(objects) => {
                if !is_target_obj(objects, target) {
                    ToneAcc::None
                } else if matches!(
                    kind,
                    TargetKind::GraveyardCard | TargetKind::GraveyardOrExiledCard
                ) {
                    ToneAcc::One(TargetTone::Beneficial)
                } else {
                    ToneAcc::One(TargetTone::Harmful)
                }
            }
            Effect::ShuffleInto { cards, .. } | Effect::ShuffleTogether { cards, .. } => {
                if is_target_obj(cards, target) {
                    ToneAcc::One(TargetTone::Harmful)
                } else {
                    ToneAcc::None
                }
            }
            Effect::ReturnTransformedAttached(how) => attached::returned(how, target),
            Effect::ReturnToBattlefield(objects)
            | Effect::Choice(
                crate::ChoiceEffect::ReturnEitherFace(objects)
                | crate::ChoiceEffect::ReturnOneOf { among: objects, .. }
                | crate::ChoiceEffect::ReturnWithinPower { among: objects, .. },
            )
            | Effect::ReturnTransformed { cards: objects, .. }
            | Effect::ReturnFlipped(objects)
            | Effect::ReturnWithLandsTapped(objects)
            | Effect::Untap(objects)
            | Effect::Regenerate(objects)
            | Effect::RegenerateThen(crate::RegenerateThen { objects, .. })
            | Effect::RemoveAllDamage(objects)
            | Effect::Explore(objects)
            | Effect::GainGraveyardCast { objects, .. }
            | Effect::GrantCardAbility(crate::effect::CardGrant { cards: objects, .. })
            | Effect::Earthbend {
                target: objects, ..
            } => tone_if(is_target_obj(objects, target), TargetTone::Beneficial),
            Effect::DealDamage { to, .. }
            | Effect::Damage(
                DamageInstruction::DealDamageExcess { to, .. }
                | DamageInstruction::DealDamageUnpreventable { to, .. }
                | DamageInstruction::DealDamageUnstoppable { to, .. },
            ) => tone_if(is_target_recipient(to, target), TargetTone::Harmful),
            Effect::Damage(DamageInstruction::DealDamageToEach { to, .. }) => {
                tone_if(is_target_obj(to, target), TargetTone::Harmful)
            }
            Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker {
                player, ..
            }) => tone_if(
                is_target_recipient(Recipients::Players(player), target),
                TargetTone::Harmful,
            ),
            Effect::Damage(DamageInstruction::DealDamageSplit { parts, .. }) => {
                let mut i = 0;
                while i < parts.len() {
                    if is_target_recipient(parts[i].0, target) {
                        return ToneAcc::One(TargetTone::Harmful);
                    }
                    i += 1;
                }
                ToneAcc::None
            }
            Effect::Damage(DamageInstruction::DamageTargetAndCreatures { index, .. }) => tone_if(
                is_target_recipient(Recipients::TargetAndCreatures(index), target),
                TargetTone::Harmful,
            ),
            Effect::ReplaceDamage {
                matching, rewrite, ..
            } => prevention::replacing(matching, rewrite, target),
            Effect::Damage(DamageInstruction::PreventDamage {
                to,
                prevention,
                then,
                ..
            }) => prevention::tone(to, prevention, then.is_some(), target),
            Effect::AddCounters { objects, kind, .. }
            | Effect::Counters(
                CounterEffect::DistributeCounters { objects, kind, .. }
                | CounterEffect::DistributeCountersBy { objects, kind, .. }
                | CounterEffect::AddCountersUpTo { objects, kind, .. }
                | CounterEffect::AddCountersBy { objects, kind, .. }
                | CounterEffect::EntersWithAdditional {
                    spells: objects,
                    kind,
                    ..
                }
                | CounterEffect::DoubleCounters {
                    objects,
                    kind: Some(kind),
                },
            )
            | Effect::Choice(crate::ChoiceEffect::Counters(crate::CounterChoice::PutUpTo {
                objects,
                kind,
                ..
            })) => {
                if is_target_obj(objects, target) {
                    counter_tone(kind, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Counters(CounterEffect::RemoveCounters {
                objects,
                kind: Some(counter),
                ..
            }) => {
                if is_target_obj(objects, target) {
                    counter_tone(counter, true)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Counters(
                CounterEffect::AddCounterOfChoice { objects, kinds }
                | CounterEffect::AddRandomMissingCounter { objects, kinds },
            ) => {
                if is_target_obj(objects, target) {
                    (kinds.iter()).fold(ToneAcc::None, |acc, &kind| {
                        acc.merge(counter_tone(kind, false))
                    })
                } else {
                    ToneAcc::None
                }
            }
            Effect::Choice(crate::ChoiceEffect::Counters(
                crate::CounterChoice::AddCountersOfChoice { objects, options },
            )) => {
                if is_target_obj(objects, target) {
                    (options.iter()).fold(ToneAcc::None, |acc, &(kind, _)| {
                        acc.merge(counter_tone(kind, false))
                    })
                } else {
                    ToneAcc::None
                }
            }
            Effect::Counters(CounterEffect::RemovePlayerCounters {
                player,
                kind: Some(counter),
                ..
            }) => {
                if is_target_player(player, target) {
                    counter_tone(counter, true)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Counters(CounterEffect::MoveCounter {
                kind: Some(kind),
                from,
                to,
            }) => {
                let mut acc = ToneAcc::None;
                if is_target_obj(from, target) {
                    acc = acc.merge(counter_tone(kind, true));
                }
                if is_target_obj(to, target) {
                    acc = acc.merge(counter_tone(kind, false));
                }
                acc
            }
            Effect::Counters(CounterEffect::AddCountersToBoth {
                first,
                second,
                kind,
                ..
            }) => {
                if is_target_obj(first, target) || is_target_obj(second, target) {
                    counter_tone(kind, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Counters(CounterEffect::AddCounterKinds { objects, kinds }) => {
                let mut acc = ToneAcc::None;
                if is_target_obj(objects, target) {
                    for &(kind, _) in kinds {
                        acc = acc.merge(counter_tone(kind, false));
                    }
                }
                acc
            }
            // The counters are of any kind; those a permanent is given are usually good.
            Effect::Counters(
                CounterEffect::MoveOneOfEachMissingCounter { to, .. }
                | CounterEffect::MoveSomeCounters { to, .. }
                | CounterEffect::PutCountersOf { to, .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(to)
                | CounterEffect::PutTriggeredCounters(to),
            ) => {
                if is_target_obj(to, target) {
                    counter_tone(CounterKind::PlusOne, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::AddPlayerCounters { player, kind, .. }
            | Effect::Counters(CounterEffect::DoublePlayerCounters {
                player,
                kind: Some(kind),
            }) => {
                if is_target_player(player, target) {
                    counter_tone(kind, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Modify {
                objects,
                modifications,
                ..
            } => {
                if is_target_obj(objects, target) {
                    modifications_tone(modifications)
                } else {
                    ToneAcc::None
                }
            }
            Effect::ModifyByChoice(by) => {
                if is_target_obj(by.objects, target) {
                    modifications_tone(by.choices)
                } else {
                    ToneAcc::None
                }
            }
            Effect::ChangeRule { rule, .. } => rule_change_tone(rule, Some(target)),
            Effect::LoseLife { player, .. }
            | Effect::Discard { player, .. }
            | Effect::DiscardUpTo { player, .. }
            | Effect::DiscardAtRandom { player, .. }
            | Effect::DiscardAnyNumberAtRandom { player }
            | Effect::LoseLifeUnlessEach {
                players: player, ..
            }
            | Effect::Mill { player, .. }
            | Effect::Turn(
                TurnEffect::LoseGame(player)
                | TurnEffect::ControlPlayer(player, _)
                | TurnEffect::ControlPlayerBy { player, .. },
            )
            | Effect::SacrificeChosen { player, .. } => {
                if is_target_player(player, target) {
                    ToneAcc::One(TargetTone::Harmful)
                } else {
                    ToneAcc::None
                }
            }
            Effect::GainLife { player, .. }
            | Effect::Draw { player, .. }
            | Effect::DrawUpTo { player, .. }
            | Effect::Scry { player, .. }
            | Effect::Surveil { player, .. }
            | Effect::Mana(
                ManaGain::Choice { player, .. }
                | ManaGain::OfKind { player, .. }
                | ManaGain::Kept { player, .. }
                | ManaGain::KeptRestricted { player, .. }
                | ManaGain::InAnyCombination { player, .. }
                | ManaGain::RestrictedCombination { player, .. }
                | ManaGain::KeptRestrictedCombination { player, .. }
                | ManaGain::InAnyCombinationOf(crate::ManaInColorsOf { player, .. })
                | ManaGain::KeptInColors(crate::KeptManaInColors { player, .. })
                | ManaGain::OfOneColor { player, .. }
                | ManaGain::TwoColors(&crate::TwoColorMana { player, .. })
                | ManaGain::Product { player },
            )
            | Effect::CreateTokens { player, .. }
            | Effect::CreateTokensTogether(player, _)
            | Effect::CreateTokensOfEach { player, .. }
            | Effect::Turn(TurnEffect::ExtraTurn(player, _) | TurnEffect::WinGame(player)) => {
                if is_target_player(player, target) {
                    ToneAcc::One(TargetTone::Beneficial)
                } else {
                    ToneAcc::None
                }
            }
            Effect::ChooseCards { among, .. } => {
                // Choosing cards from a targeted player's hand (Thoughtseize, Duress, etc.).
                if matches!(
                    among,
                    Objects::InZoneOf {
                        zone: crate::Zone::Hand,
                        players,
                        ..
                    } if is_target_player(*players, target)
                ) {
                    ToneAcc::One(TargetTone::Harmful)
                } else {
                    ToneAcc::None
                }
            }
            Effect::Keyword(kw) => keyword_tone(kw, target),
            Effect::Sequence(effects) => {
                // Flicker: exile followed at once by returning `Objects::Those` is beneficial.
                let mut acc = ToneAcc::None;
                let mut i = 0;
                while i < effects.len() {
                    if let Effect::Exile(objects) = effects[i]
                        && is_target_obj(objects, target)
                        && matches!(
                            effects.get(i + 1),
                            Some(
                                Effect::ReturnToBattlefield(Objects::Those)
                                    | Effect::ReturnTransformed {
                                        cards: Objects::Those,
                                        ..
                                    }
                            )
                        )
                    {
                        acc = acc.merge(ToneAcc::One(TargetTone::Beneficial));
                        i += 2;
                        continue;
                    }
                    acc = acc.merge(effects[i].tone_acc(target, kind));
                    i += 1;
                }
                acc
            }
            Effect::Throw(throw) => Effect::Sequence(throw.hit).tone_acc(target, kind),
            Effect::Choice(crate::ChoiceEffect::RollGroup(crate::GroupRoll { then, .. })) => {
                Effect::Sequence(then).tone_acc(target, kind)
            }
            Effect::RollDie(roll) => table_tone(roll.zero_or_less, roll.results, target, kind),
            Effect::Choice(crate::ChoiceEffect::ResultTable(results)) => {
                table_tone(&[], results, target, kind)
            }
            Effect::Choice(crate::ChoiceEffect::ClaimPrize(prize)) => prize.tone_acc(target, kind),
            Effect::Choice(crate::ChoiceEffect::FlipCoinsRange(flips)) => (flips.outcomes())
                .into_iter()
                .fold(ToneAcc::None, |acc, effect| {
                    acc.merge(effect.tone_acc(target, kind))
                }),
            Effect::Choice(crate::ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
                (rewards.iter()).fold(ToneAcc::None, |acc, effect| {
                    acc.merge(effect.tone_acc(target, kind))
                })
            }
            Effect::Choice(choice) if let Some(then) = choice.after_votes() => {
                then.tone_acc(target, kind)
            }
            Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => {
                (outcomes.iter()).fold(ToneAcc::None, |acc, effect| {
                    acc.merge(effect.tone_acc(target, kind))
                })
            }
            Effect::Choice(
                crate::ChoiceEffect::FlipPair {
                    both_heads: one,
                    both_tails: other,
                }
                | crate::ChoiceEffect::AssignPair { first: one, other }
                | crate::ChoiceEffect::FlipForOpponents {
                    won: one,
                    lost: other,
                },
            )
            | Effect::FirstWilling(_, one, other)
            | Effect::FirstToPay {
                paid: one,
                unpaid: other,
                ..
            } => one
                .tone_acc(target, kind)
                .merge(other.tone_acc(target, kind)),
            Effect::OneOf(effects)
            | Effect::Choice(
                crate::ChoiceEffect::OneOfBy { effects, .. }
                | crate::ChoiceEffect::CollectOptions { effects, .. }
                | crate::ChoiceEffect::PlaceSticker { then: effects, .. }
                | crate::ChoiceEffect::ChooseLetter(effects)
                | crate::ChoiceEffect::Joint(crate::JointChoice::DistinctPlayers(effects)),
            ) => (effects.iter()).fold(ToneAcc::None, |acc, effect| {
                acc.merge(effect.tone_acc(target, kind))
            }),
            Effect::If {
                then, otherwise, ..
            } => {
                let acc = then.tone_acc(target, kind);
                match otherwise {
                    Some(other) => acc.merge(other.tone_acc(target, kind)),
                    None => acc,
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
                crate::ChoiceEffect::ExilePiles { then: effect, .. }
                | crate::ChoiceEffect::WithOpponent { then: effect, .. }
                | crate::ChoiceEffect::UnlessSacrifices {
                    otherwise: effect, ..
                }
                | crate::ChoiceEffect::ControllersMayHaveYouDraw {
                    otherwise: effect, ..
                },
            )
            | Effect::ReplaceNextDraw {
                instead: effect, ..
            } => effect.tone_acc(target, kind),
            Effect::Repeat { body, stop, .. } => {
                let acc = body.tone_acc(target, kind);
                match stop.action() {
                    Some(action) => acc.merge(action.tone_acc(target, kind)),
                    None => acc,
                }
            }
            Effect::Discover { then, .. } => {
                then.map_or(ToneAcc::None, |e| e.tone_acc(target, kind))
            }
            Effect::Attach { .. }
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
            | Effect::SetLife { .. }
            | Effect::ExchangeControl(..)
            | Effect::SacrificeAndReturn { .. }
            | Effect::ExchangeRulesText(..)
            | Effect::Damage(
                DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. },
            )
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::AttachToPlayer { .. }
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::SetPrepared { .. }
            | Effect::DiscardCards(_)
            | Effect::Manifest(_)
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::Dig { .. }
            | Effect::ExileUntil { .. }
            | Effect::Fateseal { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::Counters(
                CounterEffect::RemoveCounters { kind: None, .. }
                | CounterEffect::RemovePlayerCounters { kind: None, .. }
                | CounterEffect::DoubleCounters { kind: None, .. }
                | CounterEffect::DoublePlayerCounters { kind: None, .. }
                | CounterEffect::MoveCounter { kind: None, .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_),
            )
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::ChangeText { .. }
            | Effect::Choose { .. }
            | Effect::Keep(_)
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(_)
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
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
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::ReplaceUntil { .. }
            | Effect::ChangeMana { .. }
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
            | Effect::Turn(
                TurnEffect::RestartGame { .. }
                | TurnEffect::EndTurn
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::ReverseTurnOrder
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::DrawGame,
            )
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::RollAgain
            | Effect::SwapTapped(_) => ToneAcc::None,
        }
    }
}
