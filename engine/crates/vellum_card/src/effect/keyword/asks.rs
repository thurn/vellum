//! Whether a keyword's instruction asks a player to choose.

use super::{CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect};
#[cfg(doc)]
use crate::effect::Effect;

impl KeywordEffect {
    /// Whether carrying it out may ask a player to choose ([`Effect::asks`]).
    pub const fn asks(&self) -> bool {
        match self {
            // Its instructions may ask as they are carried out instead of the loss.
            KeywordEffect::NextTime(next) => {
                matches!(next, crate::NextTime::LoseGame { instead } if instead.asks())
            }
            // Bolster: which of the creatures tied for the least toughness. Blight: which creature
            // gets the counters. Connive, recruit: which cards to discard. Learn: which action to take. Clash:
            // top or bottom. Fabricate, endure: counters or tokens. Exploit: what to sacrifice.
            // Populate: which token to copy. Pair: whether and with which. A Role: which of several to
            // keep. Behold: which card or permanent. A wish: which card, if any.
            // Aura swap: which Aura card, if any. Empower Jace: which Jace token.
            // Choose a sector: which one.
            // Myriad: whether to make each token, and what it attacks.
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Cipher
            | KeywordEffect::Myriad
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::AuraSwap
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::PutFromOutsideUnrevealed { .. }
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::CopyEachAndOfferCast(_)
            // Whether to pay for another look, and the order of the cards.
            | KeywordEffect::LookAgainForLife { .. } => true,
            KeywordEffect::Players(effect) => effect.asks(),
            KeywordEffect::MillUntil { .. }
            | KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::PhaseOutUntilVisitRoll { .. }
            | KeywordEffect::PhaseSwap { .. }
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Haunt
            | KeywordEffect::Paradigm
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndGrantCombatCast { .. } => false,
            KeywordEffect::FaceDown(effect) => effect.asks(),
            KeywordEffect::Combat(effect) => effect.asks(),
            KeywordEffect::NextSpell(effect) => effect.asks(),
            KeywordEffect::Designation(effect) => effect.asks(),
        }
    }
}

impl FaceDownEffect {
    /// Whether carrying it out may ask a player to choose ([`KeywordEffect::asks`]).
    pub(super) const fn asks(&self) -> bool {
        match self {
            FaceDownEffect::MayCastCopyWithNotedName => true,
            FaceDownEffect::ExileFaceDown(_)
            | FaceDownEffect::ExileFaceDownLinked(_)
            | FaceDownEffect::ExileFaceDownSeenBy { .. }
            | FaceDownEffect::ExileFaceDownLinkedSeenBy { .. }
            | FaceDownEffect::CloakShuffled(_)
            | FaceDownEffect::CloakShuffledTapped(_)
            | FaceDownEffect::ManifestShuffled(_)
            | FaceDownEffect::ReturnFaceDown(_)
            | FaceDownEffect::ReturnFaceDownUnder(..)
            | FaceDownEffect::ReturnFaceDownTappedAs(..)
            | FaceDownEffect::PutFaceDownWithNotedName { .. }
            | FaceDownEffect::ReturnFaceDownLand { .. }
            | FaceDownEffect::TurnFaceDownAs(..) => false,
        }
    }
}

impl CombatEffect {
    /// Whether carrying it out may ask a player to choose ([`KeywordEffect::asks`]).
    pub(super) const fn asks(&self) -> bool {
        match self {
            CombatEffect::ReselectAttackTarget { .. }
            | CombatEffect::ReselectAttackedPlayer(_)
            | CombatEffect::MoveAttackers { .. }
            | CombatEffect::MoveBlocker { .. }
            | CombatEffect::MayMoveBlocker { .. }
            | CombatEffect::BecomeAttacking { .. } => true,
            CombatEffect::ExchangeBlockers(_)
            | CombatEffect::EndCombatPhase
            | CombatEffect::PhasesAfterFirst(_)
            | CombatEffect::RemoveFromCombat(_)
            | CombatEffect::AttackAfterControl { .. }
            | CombatEffect::RemoveFromCombatUnblocking(_)
            | CombatEffect::SwapWhatTheyBlock(_) => false,
        }
    }
}

impl NextSpellEffect {
    /// Whether carrying it out may ask a player to choose ([`KeywordEffect::asks`]).
    pub(super) const fn asks(&self) -> bool {
        match self {
            NextSpellEffect::NextSpellCantBeCountered(_)
            | NextSpellEffect::NextSpellHas(..)
            | NextSpellEffect::NextSpellCostsLess(..)
            | NextSpellEffect::NextSpellReduction(_)
            | NextSpellEffect::NextSpellLifeCost
            | NextSpellEffect::NextSpellCascade(_)
            | NextSpellEffect::NextCascadeFor(_)
            | NextSpellEffect::NextSpellFree(..)
            | NextSpellEffect::NextSpellHasStorm(..)
            | NextSpellEffect::NextSpellMayFlash(_) => false,
        }
    }
}

impl DesignationEffect {
    /// Whether carrying it out may ask a player to choose ([`KeywordEffect::asks`]).
    pub(super) const fn asks(&self) -> bool {
        match self {
            DesignationEffect::BecomeRenowned(_)
            | DesignationEffect::Suspect(_)
            | DesignationEffect::Detain(_)
            | DesignationEffect::Unsuspect(_)
            | DesignationEffect::Ungoad(_)
            | DesignationEffect::GoadNamedHere
            | DesignationEffect::BecomeSaddled(_) => false,
        }
    }
}
