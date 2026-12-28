//! The counters an instruction of a keyword places.

use super::KeywordEffect;
use crate::counter::CounterKind;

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
            KeywordEffect::NextSpellMayFlash(next) => next.enters_with,
            KeywordEffect::ExileFaceDown(_)
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::ExileFaceDownLinked(_)
            | KeywordEffect::ExileFaceDownSeenBy { .. }
            | KeywordEffect::ExileFaceDownLinkedSeenBy { .. }
            | KeywordEffect::CloakShuffled(_)
            | KeywordEffect::CloakShuffledTapped(_)
            | KeywordEffect::ManifestShuffled(_)
            | KeywordEffect::ReturnFaceDown(_)
            | KeywordEffect::ReturnFaceDownUnder(..)
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Populate { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::CumulativeUpkeepAction(_)
            | KeywordEffect::Recover
            | KeywordEffect::BecomeRenowned(_)
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::Suspect(_)
            | KeywordEffect::Detain(_)
            | KeywordEffect::IgnoreThis
            | KeywordEffect::Unsuspect(_)
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::Cipher
            | KeywordEffect::Myriad
            | KeywordEffect::AuraSwap
            | KeywordEffect::Haunt
            | KeywordEffect::GainSuspend(_)
            | KeywordEffect::GainInExile(_)
            | KeywordEffect::GrantSpellAbility(_)
            | KeywordEffect::LinkExiled { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::NextSpellCantBeCountered(_)
            | KeywordEffect::CantBeCountered(_)
            | KeywordEffect::MoveAllCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::BecomeSaddled(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
        }
    }
}
