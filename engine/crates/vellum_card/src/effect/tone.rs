//! Whether an instruction helps or harms what a target chose, read from the card vocabulary.

mod counters;

use counters::{counter_tone, pt_tone};

use super::{Effect, Objects, Players, Recipients};
use crate::Keywords;
use crate::continuous::{Governed, Modification, PermanentRule, PtSigns, RuleChange, When};
use crate::counter::CounterKind;
use crate::index::SpecIx;
use crate::target::{TargetKind, TargetTone};

mod attached;
mod keyword;
mod next_time;
mod prevention;
mod targeted;
pub(crate) use attached::{attached_face_tone, attaches_this_to};
use keyword::keyword_tone;
use targeted::{is_target_obj, is_target_player, is_target_recipient};

/// Accumulator for combining tone signals across sub-effects or modifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToneAcc {
    /// No clear beneficial or harmful signal seen yet.
    None,
    /// Every signal seen so far agrees on one tone.
    One(TargetTone),
    /// Both beneficial and harmful signals were seen; falls back to neutral.
    Mixed,
}

impl ToneAcc {
    const fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::None, x) | (x, Self::None) => x,
            (Self::One(a), Self::One(b)) => {
                if matches!(
                    (a, b),
                    (TargetTone::Beneficial, TargetTone::Beneficial)
                        | (TargetTone::Harmful, TargetTone::Harmful)
                ) {
                    Self::One(a)
                } else {
                    Self::Mixed
                }
            }
            (Self::Mixed, _) | (_, Self::Mixed) => Self::Mixed,
        }
    }

    const fn finish(self) -> Option<TargetTone> {
        match self {
            Self::One(tone) => Some(tone),
            Self::None | Self::Mixed => None,
        }
    }
}

impl Effect {
    /// Whether it helps or harms the `target`th "target" (`kind`); `None` if mixed or unknown.
    pub fn target_tone(&self, target: SpecIx, kind: TargetKind) -> Option<TargetTone> {
        self.tone_acc(target, kind).finish()
    }

    #[allow(clippy::too_many_lines)] // One exhaustive match over Effect instructions.
    fn tone_acc(&self, target: SpecIx, kind: TargetKind) -> ToneAcc {
        match *self {
            Effect::Destroy { objects, .. }
            | Effect::Exile(objects)
            | Effect::Airbend(objects)
            | Effect::ExileUntilThisLeaves(objects)
            | Effect::Bring(super::Bring::ExileUntilLeaves { objects, .. })
            | Effect::PhaseOutUntilThisLeaves(objects)
            | Effect::ExileLinked(objects)
            | Effect::Sacrifice(objects)
            | Effect::PutIntoGraveyard(objects)
            | Effect::PutIntoLibrary { objects, .. }
            | Effect::Tap(objects)
            | Effect::SkipNextUntap(objects)
            | Effect::Goad(objects)
            | Effect::Counter(objects)
            | Effect::OnStack(super::StackEffect::CounterThenMayCopy { spell: objects, .. })
            | Effect::CounterInto {
                spells: objects, ..
            } => tone_if(is_target_obj(objects, target), TargetTone::Harmful),
            Effect::ReturnToHand(objects) => {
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
            | Effect::Choice(crate::ChoiceEffect::ReturnEitherFace(objects))
            | Effect::ReturnTransformed { cards: objects, .. }
            | Effect::Untap(objects)
            | Effect::Regenerate(objects)
            | Effect::Explore(objects)
            | Effect::GainGraveyardCast { objects, .. }
            | Effect::GrantCardAbility(crate::effect::CardGrant { cards: objects, .. })
            | Effect::Earthbend {
                target: objects, ..
            } => tone_if(is_target_obj(objects, target), TargetTone::Beneficial),
            Effect::DealDamage { to, .. }
            | Effect::DealDamageExcess { to, .. }
            | Effect::DealDamageUnpreventable { to, .. } => {
                tone_if(is_target_recipient(to, target), TargetTone::Harmful)
            }
            Effect::DealDamageToPlayerOrPlaneswalker { player, .. } => tone_if(
                is_target_recipient(Recipients::Players(player), target),
                TargetTone::Harmful,
            ),
            Effect::DealDamageSplit { parts, .. } => {
                let mut i = 0;
                while i < parts.len() {
                    if is_target_recipient(parts[i].0, target) {
                        return ToneAcc::One(TargetTone::Harmful);
                    }
                    i += 1;
                }
                ToneAcc::None
            }
            Effect::DamageTargetAndCreatures { index, .. } => tone_if(
                is_target_recipient(Recipients::TargetAndCreatures(index), target),
                TargetTone::Harmful,
            ),
            Effect::ReplaceDamage {
                rewrite:
                    crate::Rewrite::RedirectNext { to, .. }
                    | crate::Rewrite::RedirectNextEvent { to, .. },
                ..
            } => tone_if(is_target_recipient(to, target), TargetTone::Harmful),
            Effect::ReplaceDamage {
                rewrite: crate::Rewrite::DealtTo(to),
                ..
            } => tone_if(is_target_obj(to, target), TargetTone::Harmful),
            Effect::ReplaceDamage {
                matching,
                rewrite: crate::Rewrite::RedirectAllFrom { to },
                ..
            } => {
                let from_tone = match matching.to {
                    Some(from) => {
                        tone_if(is_target_recipient(from, target), TargetTone::Beneficial)
                    }
                    None => ToneAcc::None,
                };
                let to_tone = tone_if(is_target_obj(to, target), TargetTone::Harmful);
                from_tone.merge(to_tone)
            }
            Effect::PreventDamage {
                to,
                prevention,
                then,
                ..
            } => prevention::tone(to, prevention, then.is_some(), target),
            Effect::AddCounters { objects, kind, .. }
            | Effect::DistributeCounters { objects, kind, .. }
            | Effect::DistributeCountersBy { objects, kind, .. }
            | Effect::AddCountersUpTo { objects, kind, .. }
            | Effect::EntersWithAdditional {
                spells: objects,
                kind,
                ..
            }
            | Effect::DoubleCounters {
                objects,
                kind: Some(kind),
            } => {
                if is_target_obj(objects, target) {
                    counter_tone(kind, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::RemoveCounters {
                objects,
                kind: Some(counter),
                ..
            } => {
                if is_target_obj(objects, target) {
                    counter_tone(counter, true)
                } else {
                    ToneAcc::None
                }
            }
            Effect::AddCounterOfChoice { objects, kinds }
            | Effect::AddRandomMissingCounter { objects, kinds } => {
                if is_target_obj(objects, target) {
                    (kinds.iter()).fold(ToneAcc::None, |acc, &kind| {
                        acc.merge(counter_tone(kind, false))
                    })
                } else {
                    ToneAcc::None
                }
            }
            Effect::RemovePlayerCounters {
                player,
                kind: Some(counter),
                ..
            } => {
                if is_target_player(player, target) {
                    counter_tone(counter, true)
                } else {
                    ToneAcc::None
                }
            }
            Effect::MoveCounter {
                kind: Some(kind),
                from,
                to,
            } => {
                let mut acc = ToneAcc::None;
                if is_target_obj(from, target) {
                    acc = acc.merge(counter_tone(kind, true));
                }
                if is_target_obj(to, target) {
                    acc = acc.merge(counter_tone(kind, false));
                }
                acc
            }
            Effect::AddCountersToBoth {
                first,
                second,
                kind,
                ..
            } => {
                if is_target_obj(first, target) || is_target_obj(second, target) {
                    counter_tone(kind, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::AddCounterKinds { objects, kinds } => {
                let mut acc = ToneAcc::None;
                if is_target_obj(objects, target) {
                    for &(kind, _) in kinds {
                        acc = acc.merge(counter_tone(kind, false));
                    }
                }
                acc
            }
            // The counters are of any kind; those a permanent is given are usually good.
            Effect::MoveOneOfEachMissingCounter { to, .. }
            | Effect::MoveSomeCounters { to, .. }
            | Effect::PutCountersOf { to, .. }
            | Effect::PutOneOfEachTriggeredCounterKind(to) => {
                if is_target_obj(to, target) {
                    counter_tone(CounterKind::PlusOne, false)
                } else {
                    ToneAcc::None
                }
            }
            Effect::AddPlayerCounters { player, kind, .. } => {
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
            | Effect::LoseLifeUnlessEach {
                players: player, ..
            }
            | Effect::Mill { player, .. }
            | Effect::LoseGame(player)
            | Effect::ControlPlayer(player, _)
            | Effect::SacrificeChosen { player, .. } => {
                if is_target_player(player, target) {
                    ToneAcc::One(TargetTone::Harmful)
                } else {
                    ToneAcc::None
                }
            }
            Effect::GainLife { player, .. }
            | Effect::Draw { player, .. }
            | Effect::Scry { player, .. }
            | Effect::Surveil { player, .. }
            | Effect::AddMana { player, .. }
            | Effect::AddManaOfKind { player, .. }
            | Effect::AddManaKept { player, .. }
            | Effect::AddManaKeptRestricted { player, .. }
            | Effect::AddManaInAnyCombination { player, .. }
            | Effect::AddRestrictedManaInAnyCombination { player, .. }
            | Effect::AddManaInAnyCombinationOf(crate::ManaInColorsOf { player, .. })
            | Effect::AddManaKeptInColors(crate::KeptManaInColors { player, .. })
            | Effect::AddManaOfOneColor { player, .. }
            | Effect::AddManaTwoColors(&crate::TwoColorMana { player, .. })
            | Effect::AddProduct { player }
            | Effect::CreateTokens { player, .. }
            | Effect::CreateTokensTogether(player, _)
            | Effect::ExtraTurn(player, _)
            | Effect::WinGame(player) => {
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
                // Flicker ("Exile target permanent, then return it to the battlefield") is
                // beneficial when exile is immediately followed by returning `Objects::Those`.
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
            Effect::RollDie(roll) => {
                let mut acc = Effect::Sequence(roll.zero_or_less).tone_acc(target, kind);
                for row in roll.results {
                    acc = acc.merge(Effect::Sequence(row.effect).tone_acc(target, kind));
                }
                acc
            }
            Effect::Choice(crate::ChoiceEffect::FlipCoinsRange(flips)) => (flips.outcomes())
                .into_iter()
                .fold(ToneAcc::None, |acc, effect| {
                    acc.merge(effect.tone_acc(target, kind))
                }),
            Effect::Choice(crate::ChoiceEffect::FlipPair {
                both_heads: one,
                both_tails: other,
            })
            | Effect::FirstWilling(_, one, other)
            | Effect::FirstToPay {
                paid: one,
                unpaid: other,
                ..
            } => one
                .tone_acc(target, kind)
                .merge(other.tone_acc(target, kind)),
            Effect::OneOf(effects)
            | Effect::Choice(crate::ChoiceEffect::OneOfBy { effects, .. }) => (effects.iter())
                .fold(ToneAcc::None, |acc, effect| {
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
            | Effect::ForEachObject { effect, .. }
            | Effect::ForEachColor(effect)
            | Effect::WithSavedCount(_, effect)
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
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::SetLife { .. }
            | Effect::ExchangeControl(..)
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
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
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::RemoveCounters { kind: None, .. }
            | Effect::RemovePlayerCounters { kind: None, .. }
            | Effect::DoubleCounters { kind: None, .. }
            | Effect::MoveCounter { kind: None, .. }
            | Effect::RemoveAllCounters(_)
            | Effect::RemoveAllCountersFrom(_)
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::ChangeText { .. }
            | Effect::Choose { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepAndSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }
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
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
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
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::RestartGame { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::RollAgain
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_) => ToneAcc::None,
        }
    }
}

fn modifications_tone(modifications: &[Modification]) -> ToneAcc {
    let mut acc = ToneAcc::None;
    for m in modifications {
        let tone = match *m {
            Modification::ModifyPt(p, t) => pt_tone(p.into(), t.into()),
            Modification::ModifyPtLarge(p, t) => pt_tone(p, t),
            Modification::ModifyPtBy { signs, .. } => match signs {
                PtSigns::Plus => ToneAcc::One(TargetTone::Beneficial),
                PtSigns::Minus => ToneAcc::One(TargetTone::Harmful),
                PtSigns::PlusMinus | PtSigns::MinusPlus => ToneAcc::None,
            },
            Modification::AddKeywords(kw) => match kw {
                Keywords::NONE => ToneAcc::None,
                Keywords::DEFENDER => ToneAcc::One(TargetTone::Harmful),
                _ => ToneAcc::One(TargetTone::Beneficial),
            },
            Modification::AddProtection(_)
            | Modification::Grant(_)
            | Modification::GrantOthers
            | Modification::MultiplyPt { .. } => ToneAcc::One(TargetTone::Beneficial),
            Modification::Control
            | Modification::LoseAllAbilities
            | Modification::LoseNonManaAbilities
            | Modification::LoseCreatureTypes
            | Modification::LoseLandTypes
            | Modification::LoseAbility(_)
            | Modification::LoseKeywords(_)
            | Modification::LoseProtectionFrom(_)
            | Modification::LoseProtection
            | Modification::LoseWard
            | Modification::CantHaveKeywords(_) => ToneAcc::One(TargetTone::Harmful),
            Modification::AddTypes(_)
            | Modification::RemoveSubtype(_)
            | Modification::RemoveTypes(_)
            | Modification::SetTypes(_)
            | Modification::AddSubtypeWord(_)
            | Modification::SetSubtypeWord(_)
            | Modification::SetLandTypeWords(_)
            | Modification::DefinePt { .. }
            | Modification::SetColorWords(_)
            | Modification::AddColorWords(_)
            | Modification::Chosen { .. }
            | Modification::SetBasePt(_, _)
            | Modification::SwitchPt
            | Modification::GrantEscape
            | Modification::HexproofFromChosenColor
            | Modification::Lend(_)
            | Modification::BorrowKeywords { .. }
            | Modification::BorrowProtection(_)
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryCreatureType
            | Modification::GrantRetrace
            | Modification::GrantJumpStart
            | Modification::GrantDredge(_)
            | Modification::GrantMayhem
            | Modification::GrantFlashback { .. }
            | Modification::GrantToCards(_)
            | Modification::SetName(_)
            | Modification::CopyEntryChoice
            | Modification::ReadColorWordsAsChosen
            | Modification::ControlBy(_)
            | Modification::SetBasePower(_)
            | Modification::SetBaseToughness(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_) => ToneAcc::None,
        };
        acc = acc.merge(tone);
    }
    acc
}

#[allow(clippy::too_many_lines, reason = "one arm per rule change")]
fn rule_change_tone(rule: &RuleChange, target: Option<SpecIx>) -> ToneAcc {
    let matches_obj = |objects: Objects| match target {
        Some(spec) => is_target_obj(objects, spec),
        None => matches!(objects, Objects::AttachedTo),
    };
    let matches_player = |players: Players| match target {
        Some(spec) => is_target_player(players, spec),
        None => matches!(players, Players::Enchanted),
    };
    let restricting = matches!(rule.when, When::Never);
    let harmful = ToneAcc::One(TargetTone::Harmful);
    let helpful = ToneAcc::One(TargetTone::Beneficial);
    match rule.what {
        Governed::Block(objects)
        | Governed::Attack(objects)
        | Governed::AttackOrBlock(objects)
        | Governed::UntapInUntapStep(objects)
        | Governed::CantPhaseIn(objects)
        | Governed::ActivateLoyaltyAbilities(objects)
        | Governed::ActivateAbilitiesOf(objects)
            if restricting && matches_obj(objects) =>
        {
            harmful
        }
        Governed::ActivateAbilities {
            sources: crate::continuous::AbilitySources::AttachedTo,
            ..
        } if restricting && target.is_none() => harmful,
        Governed::BeBlocked(objects) if restricting && matches_obj(objects) => helpful,
        Governed::BlockAnyNumber(objects)
        | Governed::BlockAdditional(objects, _)
        | Governed::BlockAdditionalAmount(objects, _)
        | Governed::AttackDespiteDefender(objects)
            if matches_obj(objects) =>
        {
            helpful
        }
        Governed::OfPermanents {
            permanents,
            rule: PermanentRule::CantGetAnyCounters,
        } if matches_obj(permanents) => harmful,
        Governed::TakeStep(_)
        | Governed::PlayLandsNamed(_)
        | Governed::TakePhase(_)
        | Governed::PlayLands
        | Governed::CycleCards
        | Governed::GetAnyCounters
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            if restricting && matches_player(rule.players) =>
        {
            harmful
        }
        // "Creatures target opponent controls attack this turn if able."
        Governed::MustAttack(_) if matches_player(rule.players) => harmful,
        Governed::Block(_)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackYou(_)
        | Governed::AttackItsOwner(_)
        | Governed::UntapInUntapStep(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
        | Governed::ActivateAbilitiesOf(_)
        | Governed::BeBlocked(_)
        | Governed::BlockAnyNumber(_)
        | Governed::BlockAdditional(..)
        | Governed::BlockAdditionalAmount(..)
        | Governed::AttackDespiteDefender(_)
        | Governed::TakeStep(_)
        | Governed::TakePhase(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::Regenerate(_)
        | Governed::CantPhaseIn(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::Transform(_)
        | Governed::SpellXAtMost(_)
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::PlayerBeAttacked
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::CrewsWith { .. }
        | Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::Counter(_)
        | Governed::CounterBy { .. }
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::CantSearchLibraryByOpponents
        | Governed::SearchLibraries
        | Governed::CycleCards
        | Governed::EchoCostZero
        | Governed::Ignored
        | Governed::CantCauseDiscardOrSacrifice
        | Governed::CantCauseSacrifice
        | Governed::CantBeTargetedByOpponents(_)
        | Governed::CantBeTargetedByOpponentsSpells { .. }
        | Governed::CantBeTargetedBySpells { .. }
        | Governed::TargetedBySource(..)
        | Governed::CantTargetWithAbilities(_)
        | Governed::IgnoreOpponentHexproof
        | Governed::IgnoreOpponentHexproofFor(_)
        | Governed::PreventDamage { .. }
        | Governed::PreventDamageBy { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::UnlockCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::LifeForMana(_)
        | Governed::LifeForLess { .. }
        | Governed::PayLifeToCastOrActivate
        | Governed::ForbidManaLifeAndNonlandSacrifice
        | Governed::ForbidLifeAndCreatureSacrifice
        | Governed::ManaAbilitiesCostLife { .. }
        | Governed::GrantEmerge { .. }
        | Governed::GrantMadness(_)
        | Governed::GrantRebound(_)
        | Governed::GrantConspire(_)
        | Governed::PayMoreForCounters { .. }
        | Governed::GrantReplicate(_)
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::MorphCost(_)
        | Governed::ExtraLoyaltyActivations(_)
        | Governed::ExtraDevotion(_)
        | Governed::MaximumHandSize(_)
        | Governed::SpendAsAnyColor(_)
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::SpendColorAsAnyColor(..)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAsAnyColorForAnything
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::MustBlock(_)
        | Governed::MustBeBlocked(_)
        | Governed::RequireBlock { .. }
        | Governed::BlockedBy { .. }
        | Governed::BlocksOnly { .. }
        | Governed::MustAttack(_)
        | Governed::BlocksAnyIfAble(_)
        | Governed::Goaded
        | Governed::Alone { .. }
        | Governed::UnlessGreaterPower { .. }
        | Governed::OnlyAttacksAlone(_)
        | Governed::CombatLimit { .. }
        | Governed::AttackCost(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::AttackCostWithPlaneswalkersBy(_)
        | Governed::AttackCostPart { .. }
        | Governed::BlockCost(_)
        | Governed::CombatCostOn(_, _)
        | Governed::CombatCostOnBy(..)
        | Governed::ReachAgainst(..)
        | Governed::BlocksShadow(_)
        | Governed::ChooseBlocks(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PlayLandsNamed(_)
        | Governed::PlayLands
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::EnterFromZone { .. }
        | Governed::AttacksPlayerIfAble(_)
        | Governed::AttacksPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackPermanentIfAble(_)
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::EnteringCausesNoTriggers(_)
        | Governed::DyingCausesNoTriggers(_)
        | Governed::EnteringCausesNoTriggersOf { .. }
        | Governed::OfPermanents { .. }
        | Governed::GetCounters(_)
        | Governed::GetAnyCounters
        | Governed::VentureCap(_)
        | Governed::MoreSpellsThisTurn(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::PlayLinkedOneSpellPerTurn
        | Governed::PlayExiledWithThis
        | Governed::LookAtExiledWithThis
        | Governed::AttacksOthersIfAble(_)
        | Governed::MustAttackYouOrPlaneswalkers
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
        | Governed::CastFromLibraryTopWithParts { .. }
        | Governed::PlotFromLibraryTop
        | Governed::PlayOtherGraveyardsAsYours
        | Governed::PlayFromHandOf { .. }
        | Governed::PlayOpponentLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastFromOwnGraveyardExiling(_)
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::BlocksIfAble { .. }
        | Governed::AssignsCombatDamage { .. } => ToneAcc::None,
    }
}

/// `tone` if the target is one that the instruction acts on, which `named` says.
const fn tone_if(named: bool, tone: TargetTone) -> ToneAcc {
    if named {
        ToneAcc::One(tone)
    } else {
        ToneAcc::None
    }
}
