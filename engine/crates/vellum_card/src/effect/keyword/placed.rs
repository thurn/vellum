//! The counters an instruction of a keyword places.

use super::{CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect};
use crate::characteristics::Keywords;
use crate::counter::CounterKind;

/// The keyword counters [`KeywordEffect::CopyKeywordCounters`] compares, in the order Oracle
/// text lists their keywords.
const COPIED: [CounterKind; 12] = [
    CounterKind::Haste,
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::DoubleStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Indestructible,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
];

impl KeywordEffect {
    /// The kind of counter it places on an object or player, if any.
    pub const fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Incubate { .. } => Some(CounterKind::PlusOne),
            KeywordEffect::EmpowerJace(_) => Some(CounterKind::Loyalty),
            KeywordEffect::Blight { .. } => Some(CounterKind::MinusOne),
            KeywordEffect::MoveCounters { kind, .. } => Some(*kind),
            KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::MillUntil { .. }
            | KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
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
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::AuraSwap
            | KeywordEffect::Haunt
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::PutFromOutsideUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
            KeywordEffect::FaceDown(effect) => effect.placed_counter(),
            KeywordEffect::Combat(effect) => effect.placed_counter(),
            KeywordEffect::NextSpell(effect) => effect.placed_counter(),
            KeywordEffect::Designation(effect) => effect.placed_counter(),
        }
    }

    /// The keyword counters that [`KeywordEffect::CopyKeywordCounters`] of `keywords` may put,
    /// in the order Oracle text lists them.
    pub fn copied_counters(keywords: Keywords) -> impl Iterator<Item = CounterKind> {
        (COPIED.into_iter()).filter(move |kind| keywords.contains(kind.keywords()))
    }
}

impl FaceDownEffect {
    /// The kind of counter it places, if any ([`KeywordEffect::placed_counter`]).
    pub(super) const fn placed_counter(&self) -> Option<CounterKind> {
        match self {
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
            | FaceDownEffect::TurnFaceDownAs(..)
            | FaceDownEffect::MayCastCopyWithNotedName => None,
        }
    }
}

impl CombatEffect {
    /// The kind of counter it places, if any ([`KeywordEffect::placed_counter`]).
    pub(super) const fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            CombatEffect::EndCombatPhase
            | CombatEffect::PhasesAfterFirst(_)
            | CombatEffect::ReselectAttackTarget { .. }
            | CombatEffect::ReselectAttackedPlayer(_)
            | CombatEffect::MoveAttackers { .. }
            | CombatEffect::AttackAfterControl { .. }
            | CombatEffect::RemoveFromCombat(_)
            | CombatEffect::RemoveFromCombatUnblocking(_)
            | CombatEffect::SwapWhatTheyBlock(_)
            | CombatEffect::MoveBlocker { .. }
            | CombatEffect::MayMoveBlocker { .. }
            | CombatEffect::BecomeAttacking { .. }
            | CombatEffect::ExchangeBlockers(_) => None,
        }
    }
}

impl NextSpellEffect {
    /// The kind of counter it places, if any ([`KeywordEffect::placed_counter`]).
    pub(super) const fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            NextSpellEffect::NextSpellMayFlash(next) => next.enters_with,
            NextSpellEffect::NextSpellCantBeCountered(_)
            | NextSpellEffect::NextSpellHas(..)
            | NextSpellEffect::NextSpellCostsLess(..)
            | NextSpellEffect::NextSpellReduction(_)
            | NextSpellEffect::NextSpellLifeCost
            | NextSpellEffect::NextSpellCascade(_)
            | NextSpellEffect::NextCascadeFor(_)
            | NextSpellEffect::NextSpellFree(..)
            | NextSpellEffect::NextSpellHasStorm(..) => None,
        }
    }
}

impl DesignationEffect {
    /// The kind of counter it places, if any ([`KeywordEffect::placed_counter`]).
    pub(super) const fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            DesignationEffect::BecomeRenowned(_)
            | DesignationEffect::Suspect(_)
            | DesignationEffect::Detain(_)
            | DesignationEffect::Unsuspect(_)
            | DesignationEffect::Ungoad(_)
            | DesignationEffect::GoadNamedHere
            | DesignationEffect::BecomeSaddled(_) => None,
        }
    }
}
