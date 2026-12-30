//! The counters an instruction of a keyword places.

use super::KeywordEffect;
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
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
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
            KeywordEffect::NextSpellMayFlash(next) => next.enters_with,
            KeywordEffect::ExileFaceDown(_)
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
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
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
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
            | KeywordEffect::ExileAndCollectEvidence { .. } => None,
        }
    }

    /// The keyword counters that [`KeywordEffect::CopyKeywordCounters`] of `keywords` may put,
    /// in the order Oracle text lists them.
    pub fn copied_counters(keywords: Keywords) -> impl Iterator<Item = CounterKind> {
        (COPIED.into_iter()).filter(move |kind| keywords.contains(kind.keywords()))
    }
}
