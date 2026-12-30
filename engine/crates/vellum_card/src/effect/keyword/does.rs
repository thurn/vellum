//! What a keyword's instruction does by itself, which [`Effect`]'s walkers ask of it.

use super::KeywordEffect;
#[cfg(doc)]
use crate::effect::Effect;

impl KeywordEffect {
    /// Whether it may put a permanent onto the battlefield ([`Effect::enters_itself`]).
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
    pub const fn enters_itself(&self) -> bool {
        match self {
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::ExileFaceDown(_)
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
            | KeywordEffect::ReturnFaceDownLand { .. }
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Myriad
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::Mobilize { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::CreateAttached { .. }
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
            | KeywordEffect::Ungoad(_)
            | KeywordEffect::GoadNamedHere
            | KeywordEffect::RepeatDamageWatch(_, _)
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. }
            | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::ExchangeBlockers(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
            | KeywordEffect::ExileAndGrantCombatCast { .. }
            | KeywordEffect::Paradigm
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
            | KeywordEffect::MoveAllCountersOfKind { .. }
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::Players(_)
            | KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellReduction(_)
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::NextSpellCascade(_)
            | KeywordEffect::NextCascadeFor(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::BecomeSaddled(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndCollectEvidence { .. } => false,
            KeywordEffect::ReturnConverted(_) => true,
        }
    }

    /// Whether it may make a player draw a card ([`Effect::draws_itself`]).
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
    pub const fn draws_itself(&self) -> bool {
        match self {
            KeywordEffect::Connive { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_) => true,
            KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::ExileFaceDown(_)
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
            | KeywordEffect::ReturnFaceDownLand { .. }
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::CreateAttached { .. }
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
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. }
            | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::ExchangeBlockers(_)
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::CopyEachAndOfferCast(_)
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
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
            | KeywordEffect::NextSpellCascade(_)
            | KeywordEffect::NextCascadeFor(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextResolveToHand { .. }
            | KeywordEffect::ExileOnResolve(_)
            | KeywordEffect::BecomeSaddled(_)
            | KeywordEffect::DestroyThenDamageByPower { .. }
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::WishUnrevealed { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndCollectEvidence { .. } => false,
        }
    }
}
