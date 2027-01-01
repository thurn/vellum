//! Whether a keyword action helps or harms the target it acts on.

use super::{
    ToneAcc, attached_face_tone, is_target_obj, is_target_recipient, modifications_tone, next_time,
    tone_if,
};
use crate::effect::{
    AnteEffect, CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect,
    Recipients,
};
use crate::index::SpecIx;
use crate::target::TargetTone;

pub(super) fn keyword_tone(kw: &KeywordEffect, target: SpecIx) -> ToneAcc {
    match *kw {
        // It can no longer block.
        KeywordEffect::ShuffleIntoTop { card: objects, .. }
        | KeywordEffect::Ante(&AnteEffect::Ante(objects))
        | KeywordEffect::ExcessToController { to: objects, .. } => {
            tone_if(is_target_obj(objects, target), TargetTone::Harmful)
        }
        KeywordEffect::Connive { objects, .. }
        | KeywordEffect::Endure { objects, .. }
        | KeywordEffect::ReturnConverted(objects)
        | KeywordEffect::CombatOnly(objects)
        | KeywordEffect::RepeatDamageWatch(objects, _) => {
            if is_target_obj(objects, target) {
                ToneAcc::One(TargetTone::Beneficial)
            } else {
                ToneAcc::None
            }
        }
        KeywordEffect::ModifyAtRandom(by) => {
            if is_target_obj(by.objects, target) {
                modifications_tone(by.choices)
            } else {
                ToneAcc::None
            }
        }
        KeywordEffect::DestroyThenDamageByPower { objects, player } => tone_if(
            is_target_obj(objects, target)
                || is_target_recipient(Recipients::Players(player), target),
            TargetTone::Harmful,
        ),
        KeywordEffect::NextTime(next) => next_time::tone(next, target),
        KeywordEffect::MillUntil { player, .. } => tone_if(
            is_target_recipient(Recipients::Players(player), target),
            TargetTone::Harmful,
        ),
        KeywordEffect::ExtraTurn(extra) => next_time::extra_turn(extra.player, target),
        KeywordEffect::CreateAttached { token, to, .. } => {
            if is_target_obj(to, target) {
                match attached_face_tone(token.front()) {
                    Some(tone) => ToneAcc::One(tone),
                    None => ToneAcc::None,
                }
            } else {
                ToneAcc::None
            }
        }
        // Whether a new owner helps or harms depends on who owned the card before.
        KeywordEffect::Ante(
            &(AnteEffect::ReturnFromAnte { .. }
            | AnteEffect::BecomeOwner { .. }
            | AnteEffect::ExchangeWithLibraryTop(_)
            | AnteEffect::ExchangeOwnership { .. }),
        )
        // The cards it moves are those another instruction chose.
        | KeywordEffect::BuryThoseRestOnTop { .. }
        // Whether losing its text helps or harms depends on the creature.
        | KeywordEffect::Bolster { .. }
        | KeywordEffect::Recruit { .. }
        | KeywordEffect::RemoveAllBut { .. }
        | KeywordEffect::Learn(_)
        | KeywordEffect::Clash { .. }
        | KeywordEffect::DoublingFlips { .. }
        | KeywordEffect::Fabricate { .. }
        | KeywordEffect::Exploit
        | KeywordEffect::Populate { .. }
        | KeywordEffect::PopulateArriving { .. }
        | KeywordEffect::EmpowerJace(_)
        | KeywordEffect::RememberSacrificedOnSpell
        | KeywordEffect::NoteNumberOnSpell(_)
        | KeywordEffect::ChooseSector
        | KeywordEffect::RememberPlayer { .. }
        | KeywordEffect::Incubate { .. }
        | KeywordEffect::Investigate { .. }
        | KeywordEffect::InvestigateTimes { .. }
        | KeywordEffect::PairedWith(_)
        | KeywordEffect::Echo
        | KeywordEffect::CumulativeUpkeepAction(_)
        | KeywordEffect::Recover
        | KeywordEffect::Pair { .. }
        | KeywordEffect::Champion { .. }
        | KeywordEffect::Blight { .. }
        | KeywordEffect::LookAgainForLife { .. }
        | KeywordEffect::Harness
        | KeywordEffect::NoteManaSpent
        | KeywordEffect::NoteManaAmountSpent
        | KeywordEffect::CopyEachAndOfferCast(_)
        | KeywordEffect::ReflectPrevented
        | KeywordEffect::IgnoreThis
        | KeywordEffect::MayPayToEnd(_)
        | KeywordEffect::Convert(_)
        | KeywordEffect::PhaseIn(_)
        | KeywordEffect::PhaseOutUntilVisitRoll { .. }
        | KeywordEffect::PhaseSwap { .. }
        | KeywordEffect::RollPlanarDie
        | KeywordEffect::Cipher
        | KeywordEffect::ExileAndGrantCombatCast { .. }
        | KeywordEffect::Paradigm
        | KeywordEffect::Myriad
        | KeywordEffect::FightPairedTokens { .. }
        | KeywordEffect::Mobilize { .. }
        | KeywordEffect::AuraSwap
        | KeywordEffect::Haunt
        | KeywordEffect::DelayForCountersPut(_)
        | KeywordEffect::GainSuspend(_)
        | KeywordEffect::GainInExile(_)
        | KeywordEffect::GrantSpellAbility(_)
        | KeywordEffect::LinkExiled { .. }
        | KeywordEffect::DigBothAndFight { .. }
        | KeywordEffect::CantBeCountered(_)
        | KeywordEffect::MoveAllCounters { .. }
        | KeywordEffect::MoveAllCountersOfKind { .. }
        | KeywordEffect::MoveCounters { .. }
        | KeywordEffect::CopyKeywordCounters { .. }
        | KeywordEffect::Players(_)
        | KeywordEffect::MayPlaneswalk(_)
        | KeywordEffect::ChaosEnsues
        | KeywordEffect::NextResolveToHand { .. }
        | KeywordEffect::ExileOnResolve(_)
        | KeywordEffect::Behold { .. }
        | KeywordEffect::WishUnrevealed { .. }
        | KeywordEffect::PutFromOutsideUnrevealed { .. }
        | KeywordEffect::ChooseRandomNumber { .. }
        | KeywordEffect::ChangeLoyalty(_)
        | KeywordEffect::CollectEvidenceX(_)
        | KeywordEffect::DiscardSharingNames { .. }
        | KeywordEffect::ManaOfMilledSymbols(_)
        | KeywordEffect::ExileAndCollectEvidence { .. } => ToneAcc::None,
        KeywordEffect::FaceDown(effect) => face_down_tone(effect, target),
        KeywordEffect::Combat(effect) => combat_tone(effect, target),
        KeywordEffect::NextSpell(effect) => next_spell_tone(effect),
        KeywordEffect::Designation(effect) => designation_tone(effect, target),
    }
}

/// [`keyword_tone`] of a [`FaceDownEffect`].
fn face_down_tone(effect: FaceDownEffect, target: SpecIx) -> ToneAcc {
    match effect {
        FaceDownEffect::ExileFaceDown(objects)
        | FaceDownEffect::ExileFaceDownLinked(objects)
        | FaceDownEffect::ExileFaceDownSeenBy { cards: objects, .. }
        | FaceDownEffect::ExileFaceDownLinkedSeenBy { cards: objects, .. }
        | FaceDownEffect::CloakShuffled(objects)
        | FaceDownEffect::CloakShuffledTapped(objects)
        | FaceDownEffect::ManifestShuffled(objects) => {
            tone_if(is_target_obj(objects, target), TargetTone::Harmful)
        }
        FaceDownEffect::ReturnFaceDown(objects)
        | FaceDownEffect::ReturnFaceDownUnder(objects, _)
        | FaceDownEffect::ReturnFaceDownTappedAs(objects, ..)
        | FaceDownEffect::PutFaceDownWithNotedName { objects, .. }
        | FaceDownEffect::ReturnFaceDownLand { cards: objects, .. } => {
            if is_target_obj(objects, target) {
                ToneAcc::One(TargetTone::Beneficial)
            } else {
                ToneAcc::None
            }
        }
        FaceDownEffect::TurnFaceDownAs(..) | FaceDownEffect::MayCastCopyWithNotedName => {
            ToneAcc::None
        }
    }
}

/// [`keyword_tone`] of a [`CombatEffect`].
fn combat_tone(effect: CombatEffect, target: SpecIx) -> ToneAcc {
    match effect {
        CombatEffect::RemoveFromCombat(objects)
        | CombatEffect::RemoveFromCombatUnblocking(objects)
        | CombatEffect::SwapWhatTheyBlock(objects)
        | CombatEffect::MoveBlocker { blocker: objects }
        | CombatEffect::MayMoveBlocker { blocker: objects }
        | CombatEffect::BecomeAttacking { objects, .. }
        | CombatEffect::ReselectAttackedPlayer(objects)
        | CombatEffect::ReselectAttackTarget {
            attackers: objects, ..
        }
        | CombatEffect::MoveAttackers {
            attackers: objects, ..
        } => {
            if is_target_obj(objects, target) {
                ToneAcc::One(TargetTone::Beneficial)
            } else {
                ToneAcc::None
            }
        }
        // The player whose creature it was is attacked with it.
        CombatEffect::AttackAfterControl { creatures, player } => tone_if(
            is_target_obj(creatures, target)
                || is_target_recipient(Recipients::Players(player), target),
            TargetTone::Harmful,
        ),
        CombatEffect::EndCombatPhase
        | CombatEffect::PhasesAfterFirst(_)
        // It helps whichever attacker gets the weaker blockers.
        | CombatEffect::ExchangeBlockers(_) => ToneAcc::None,
    }
}

/// [`keyword_tone`] of a [`NextSpellEffect`].
fn next_spell_tone(effect: NextSpellEffect) -> ToneAcc {
    match effect {
        NextSpellEffect::NextSpellCantBeCountered(_)
        | NextSpellEffect::NextSpellHas(..)
        | NextSpellEffect::NextSpellCostsLess(..)
        | NextSpellEffect::NextSpellReduction(_)
        | NextSpellEffect::NextSpellLifeCost
        | NextSpellEffect::NextSpellCascade(_)
        | NextSpellEffect::NextCascadeFor(_)
        | NextSpellEffect::NextSpellFree(..)
        | NextSpellEffect::NextSpellHasStorm(..)
        | NextSpellEffect::NextSpellMayFlash(_) => ToneAcc::None,
    }
}

/// [`keyword_tone`] of a [`DesignationEffect`].
fn designation_tone(effect: DesignationEffect, target: SpecIx) -> ToneAcc {
    match effect {
        DesignationEffect::Detain(objects) | DesignationEffect::Suspect(objects) => {
            tone_if(is_target_obj(objects, target), TargetTone::Harmful)
        }
        DesignationEffect::Unsuspect(objects)
        | DesignationEffect::Ungoad(objects)
        | DesignationEffect::BecomeRenowned(objects) => {
            if is_target_obj(objects, target) {
                ToneAcc::One(TargetTone::Beneficial)
            } else {
                ToneAcc::None
            }
        }
        DesignationEffect::GoadNamedHere | DesignationEffect::BecomeSaddled(_) => ToneAcc::None,
    }
}
