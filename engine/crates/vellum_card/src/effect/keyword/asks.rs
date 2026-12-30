//! Whether a keyword's instruction asks a player to choose.

use super::KeywordEffect;
#[cfg(doc)]
use crate::effect::Effect;

impl KeywordEffect {
    /// Whether carrying it out may ask a player to choose ([`Effect::asks`]).
    #[allow(clippy::too_many_lines, reason = "one arm per keyword instruction")]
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
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Cipher
            | KeywordEffect::MayCastCopyWithNotedName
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
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::DigBothAndFight { .. }
            | KeywordEffect::ReselectAttackTarget { .. }
            | KeywordEffect::ReselectAttackedPlayer(_)
            | KeywordEffect::MoveAttackers { .. }
            | KeywordEffect::MoveBlocker { .. }
            | KeywordEffect::MayMoveBlocker { .. } | KeywordEffect::BecomeAttacking { .. }
            | KeywordEffect::CopyEachAndOfferCast(_)
            // Whether to pay for another look, and the order of the cards.
            | KeywordEffect::LookAgainForLife { .. } => true,
            KeywordEffect::Players(effect) => effect.asks(),
            KeywordEffect::ExchangeBlockers(_)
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
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::BecomeRenowned(_)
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
            | KeywordEffect::RemoveFromCombat(_)
            | KeywordEffect::AttackAfterControl { .. }
            | KeywordEffect::RemoveFromCombatUnblocking(_)
            | KeywordEffect::SwapWhatTheyBlock(_)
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
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::FightPairedTokens { .. }
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ExileAndGrantCombatCast { .. } => false,
        }
    }
}
