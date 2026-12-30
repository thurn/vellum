//! Whether a keyword action helps or harms the target it acts on.

use super::{
    ToneAcc, attached_face_tone, is_target_obj, is_target_recipient, modifications_tone, next_time,
    tone_if,
};
use crate::effect::{AnteEffect, KeywordEffect, Recipients};
use crate::index::SpecIx;
use crate::target::TargetTone;

#[allow(clippy::too_many_lines)] // One exhaustive match, a line per keyword.
pub(super) fn keyword_tone(kw: &KeywordEffect, target: SpecIx) -> ToneAcc {
    match *kw {
        // It can no longer block.
        KeywordEffect::ExileFaceDown(objects)
        | KeywordEffect::ShuffleIntoTop { card: objects, .. }
        | KeywordEffect::ExileFaceDownLinked(objects)
        | KeywordEffect::ExileFaceDownSeenBy { cards: objects, .. }
        | KeywordEffect::ExileFaceDownLinkedSeenBy { cards: objects, .. }
        | KeywordEffect::CloakShuffled(objects)
        | KeywordEffect::CloakShuffledTapped(objects)
        | KeywordEffect::ManifestShuffled(objects)
        | KeywordEffect::Detain(objects)
        | KeywordEffect::Ante(&AnteEffect::Ante(objects))
        | KeywordEffect::ExcessToController { to: objects, .. }
        | KeywordEffect::Suspect(objects) => {
            tone_if(is_target_obj(objects, target), TargetTone::Harmful)
        }
        KeywordEffect::Connive { objects, .. }
        | KeywordEffect::Endure { objects, .. }
        | KeywordEffect::ReturnFaceDown(objects)
        | KeywordEffect::ReturnFaceDownUnder(objects, _)
        | KeywordEffect::ReturnFaceDownTappedAs(objects, ..)
        | KeywordEffect::PutFaceDownWithNotedName { objects, .. }
        | KeywordEffect::ReturnConverted(objects)
        | KeywordEffect::ReturnFaceDownLand { cards: objects, .. }
        | KeywordEffect::Unsuspect(objects)
        | KeywordEffect::Ungoad(objects)
        | KeywordEffect::CombatOnly(objects)
        | KeywordEffect::RepeatDamageWatch(objects, _)
        | KeywordEffect::RemoveFromCombat(objects)
        | KeywordEffect::RemoveFromCombatUnblocking(objects)
        | KeywordEffect::SwapWhatTheyBlock(objects)
        | KeywordEffect::MoveBlocker { blocker: objects }
        | KeywordEffect::MayMoveBlocker { blocker: objects }
        | KeywordEffect::BecomeAttacking { objects, .. }
        | KeywordEffect::ReselectAttackedPlayer(objects)
        | KeywordEffect::ReselectAttackTarget {
            attackers: objects, ..
        }
        | KeywordEffect::MoveAttackers {
            attackers: objects, ..
        }
        | KeywordEffect::BecomeRenowned(objects) => {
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
        // The player whose creature it was is attacked with it.
        KeywordEffect::AttackAfterControl { creatures, player } => tone_if(
            is_target_obj(creatures, target)
                || is_target_recipient(Recipients::Players(player), target),
            TargetTone::Harmful,
        ),
        KeywordEffect::NextTime(next) => next_time::tone(next, target),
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
        // Whether losing its text helps or harms depends on the creature.
        | KeywordEffect::TurnFaceDownAs(..)
        | KeywordEffect::Bolster { .. }
        | KeywordEffect::Recruit { .. }
        | KeywordEffect::RemoveAllBut { .. }
        | KeywordEffect::Learn(_)
        | KeywordEffect::EndCombatPhase
        // It helps whichever attacker gets the weaker blockers.
        | KeywordEffect::ExchangeBlockers(_)
        | KeywordEffect::Clash { .. }
        | KeywordEffect::Fabricate { .. }
        | KeywordEffect::Exploit
        | KeywordEffect::Populate { .. }
        | KeywordEffect::PopulateArriving { .. }
        | KeywordEffect::EmpowerJace(_)
        | KeywordEffect::RememberSacrificedOnSpell
        | KeywordEffect::NoteNumberOnSpell(_)
        | KeywordEffect::ChooseSector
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
        | KeywordEffect::RollPlanarDie
        | KeywordEffect::GoadNamedHere
        | KeywordEffect::Cipher
        | KeywordEffect::MayCastCopyWithNotedName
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
        | KeywordEffect::NextSpellCantBeCountered(_)
        | KeywordEffect::CantBeCountered(_)
        | KeywordEffect::MoveAllCounters { .. }
        | KeywordEffect::MoveAllCountersOfKind { .. }
        | KeywordEffect::MoveCounters { .. }
        | KeywordEffect::CopyKeywordCounters { .. }
        | KeywordEffect::Players(_)
        | KeywordEffect::NextSpellHas(..)
        | KeywordEffect::NextSpellCostsLess(..)
        | KeywordEffect::NextSpellReduction(_)
        | KeywordEffect::NextSpellLifeCost
        | KeywordEffect::NextSpellCascade(_) | KeywordEffect::NextCascadeFor(_) | KeywordEffect::MayPlaneswalk(_) | KeywordEffect::ChaosEnsues
        | KeywordEffect::NextSpellFree(..)
        | KeywordEffect::NextSpellHasStorm(..)
        | KeywordEffect::NextSpellMayFlash(_)
        | KeywordEffect::NextResolveToHand { .. }
        | KeywordEffect::ExileOnResolve(_)
        | KeywordEffect::BecomeSaddled(_)
        | KeywordEffect::Behold { .. }
        | KeywordEffect::WishUnrevealed { .. }
        | KeywordEffect::ChooseRandomNumber { .. }
        | KeywordEffect::ChangeLoyalty(_)
        | KeywordEffect::CollectEvidenceX(_)
        | KeywordEffect::DiscardSharingNames { .. }
        | KeywordEffect::ManaOfMilledSymbols(_)
        | KeywordEffect::ExileAndCollectEvidence { .. } => ToneAcc::None,
    }
}
