//! The player who does what an instruction of a keyword says.

use super::KeywordEffect;
use crate::effect::{ExtraTurn, NextTime, Players};

impl KeywordEffect {
    /// The player who carries it out, for rendering a clause about them.
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
    pub const fn subject(&self) -> Option<Players> {
        match self {
            KeywordEffect::Ante(ante) => ante.subject(),
            KeywordEffect::Players(effect) => Some(*effect.players()),
            KeywordEffect::Bolster { player, .. }
            | KeywordEffect::Blight { player, .. }
            | KeywordEffect::Learn(player)
            | KeywordEffect::ExtraTurn(ExtraTurn { player, .. })
            | KeywordEffect::NextTime(
                NextTime::SkipUntapStep(player)
                | NextTime::SkipDrawStep(player)
                | NextTime::SkipPhase(player, _)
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
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::AuraSwap
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::ReturnFaceDownLand { .. }
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::CopyEachAndOfferCast(_) => Some(Players::You),
            KeywordEffect::ExileFaceDown(_)
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::ExileFaceDownLinked(_)
            | KeywordEffect::ExileFaceDownSeenBy { .. }
            | KeywordEffect::ExileFaceDownLinkedSeenBy { .. }
            | KeywordEffect::CloakShuffled(_)
            | KeywordEffect::CloakShuffledTapped(_)
            | KeywordEffect::ManifestShuffled(_)
            | KeywordEffect::ReturnFaceDown(_)
            | KeywordEffect::ReturnFaceDownUnder(..)
            | KeywordEffect::ReturnFaceDownTappedAs(..)
            | KeywordEffect::PutFaceDownWithNotedName { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::BecomeRenowned(_)
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::Suspect(_)
            | KeywordEffect::Detain(_)
            | KeywordEffect::TurnFaceDownAs(..)
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Unsuspect(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(_)
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::RollPlanarDie
            | KeywordEffect::ReturnConverted(_)
            | KeywordEffect::Ungoad(_)
            | KeywordEffect::GoadNamedHere
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. } | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::ExchangeBlockers(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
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
            | KeywordEffect::NextSpellCantBeCountered(_)
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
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
            | KeywordEffect::DestroyThenDamageByPower { .. }
            // Its permanents are the subject of the sentence, not the player.
            | KeywordEffect::NextTime(
                NextTime::AdaptAsBare(_)
                | NextTime::ReturnAsYouUntap(_)
                | NextTime::KeepTapped(..)
                | NextTime::KeepAllTapped(..)
                | NextTime::TapAndSkipUntapOf { .. }
                | NextTime::SkipUntapOf { .. }
                | NextTime::SkipUntaps { .. }
                // "The next time" is the subject.
                | NextTime::LoseGame { .. },
            ) => None,
        }
    }
}
