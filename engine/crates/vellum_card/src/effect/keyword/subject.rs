//! The player who does what an instruction of a keyword says.

use super::{CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect};
use crate::effect::{ExtraTurn, NextTime, Players};

impl KeywordEffect {
    /// The player who carries it out, for rendering a clause about them.
    pub const fn subject(&self) -> Option<Players> {
        match self {
            KeywordEffect::Ante(ante) => ante.subject(),
            KeywordEffect::Players(effect) => Some(*effect.players()),
            KeywordEffect::Bolster { player, .. }
            | KeywordEffect::Blight { player, .. }
            | KeywordEffect::MillUntil { player, .. }
            | KeywordEffect::Learn(player)
            | KeywordEffect::ExtraTurn(ExtraTurn { player, .. })
            | KeywordEffect::NextTime(
                NextTime::SkipUntapStep(player)
                | NextTime::SkipDrawStep(player)
                | NextTime::SkipPhase(player, _)
| NextTime::SkipPhaseThisTurn(player, _)
                | NextTime::SkipTurn(player),
            )
            | KeywordEffect::Populate { player }
            | KeywordEffect::PopulateArriving { player, .. }
            | KeywordEffect::CollectEvidenceX(player)
            | KeywordEffect::DiscardSharingNames { player, .. }
            | KeywordEffect::ManaOfMilledSymbols(player)
            | KeywordEffect::Investigate { player, .. }
            | KeywordEffect::Recruit { player, .. }
            | KeywordEffect::InvestigateTimes { player, .. }
            | KeywordEffect::Incubate { player, .. }
            | KeywordEffect::CreateAttached { player, .. } => Some(*player),
            KeywordEffect::Clash { .. }
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::PutFromOutsideUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::AuraSwap
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::CopyEachAndOfferCast(_) => Some(Players::You),
            KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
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
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::Haunt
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
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            // Its permanents are the subject of the sentence, not the player.
            | KeywordEffect::NextTime(
                NextTime::AdaptAsBare(_)
                | NextTime::SurviveDestruction(_)
                | NextTime::ReturnAsYouUntap(_)
                | NextTime::KeepTapped(..)
                | NextTime::KeepAllTapped(..)
                | NextTime::TapAndSkipUntapOf { .. }
                | NextTime::SkipUntapOf { .. }
                | NextTime::SkipUntaps { .. }
                // "The next time" is the subject.
                | NextTime::LoseGame { .. },
            ) => None,
            KeywordEffect::FaceDown(effect) => effect.subject(),
            KeywordEffect::Combat(effect) => effect.subject(),
            KeywordEffect::NextSpell(effect) => effect.subject(),
            KeywordEffect::Designation(effect) => effect.subject(),
        }
    }
}

impl FaceDownEffect {
    /// The player who carries it out ([`KeywordEffect::subject`]).
    pub(super) const fn subject(&self) -> Option<Players> {
        match self {
            FaceDownEffect::ReturnFaceDownLand { .. } => Some(Players::You),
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
            | FaceDownEffect::TurnFaceDownAs(..)
            | FaceDownEffect::MayCastCopyWithNotedName => None,
        }
    }
}

impl CombatEffect {
    /// The player who carries it out ([`KeywordEffect::subject`]).
    pub(super) const fn subject(&self) -> Option<Players> {
        match self {
            CombatEffect::EndCombatPhase => Some(Players::You),
            CombatEffect::PhasesAfterFirst(_)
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
    /// The player who carries it out ([`KeywordEffect::subject`]).
    pub(super) const fn subject(&self) -> Option<Players> {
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
            | NextSpellEffect::NextSpellMayFlash(_) => None,
        }
    }
}

impl DesignationEffect {
    /// The player who carries it out ([`KeywordEffect::subject`]).
    pub(super) const fn subject(&self) -> Option<Players> {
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
