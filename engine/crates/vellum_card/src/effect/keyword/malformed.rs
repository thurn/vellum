//! What the definition check asks of a keyword's instruction by itself ([`crate::Malformed`]).

use super::{FaceDownEffect, KeywordEffect, NextSpellEffect, next_resolve};
use crate::effect::{Objects, Players};
use crate::ids::Zone;

impl KeywordEffect {
    /// What the definition check asks of the entry alone, apart from its operands
    /// ([`crate::Malformed`]). Bolster, face-down exile, connive, recruit, learn, clash, populate,
    /// incubate, investigate and attached creation ask nothing more. The next spell is given one
    /// keyword that pays with objects, or costs less by a number the engine has a rule for.
    #[allow(clippy::too_many_lines)] // One arm per KeywordEffect variant.
    pub const fn check(&self) -> Result<(), crate::Malformed> {
        match self {
            KeywordEffect::ExileOnResolve(
                Objects::TriggeredOn | Objects::TriggeredOnIn(Zone::Stack),
            )
            | KeywordEffect::Bolster { .. }
            | KeywordEffect::Blight { .. }
            | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::PairedWith(_)
            | KeywordEffect::Connive { .. }
            | KeywordEffect::Recruit { .. }
            | KeywordEffect::Learn(_)
            | KeywordEffect::Clash { .. }
            | KeywordEffect::DoublingFlips { .. }
            | KeywordEffect::Fabricate { .. }
            | KeywordEffect::Endure { .. }
            | KeywordEffect::Exploit
            | KeywordEffect::Populate { .. }
            | KeywordEffect::PopulateArriving { .. }
            | KeywordEffect::EmpowerJace(_)
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_)
            | KeywordEffect::ChooseSector
            | KeywordEffect::MillUntil { .. }
            | KeywordEffect::RememberPlayer { .. }
            | KeywordEffect::Investigate { .. }
            | KeywordEffect::InvestigateTimes { .. }
            | KeywordEffect::Incubate { .. }
            | KeywordEffect::CreateAttached { .. }
            | KeywordEffect::Echo
            | KeywordEffect::Recover
            | KeywordEffect::Pair { .. }
            | KeywordEffect::Champion { .. }
            | KeywordEffect::CombatOnly(_)
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Convert(_)
            | KeywordEffect::PhaseIn(Objects::Carried)
            | KeywordEffect::PhaseOutUntilVisitRoll { .. }
            | KeywordEffect::PhaseSwap { .. }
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
            | KeywordEffect::MoveCounters { .. }
            | KeywordEffect::CopyKeywordCounters { .. }
            | KeywordEffect::DestroyThenDamageByPower { .. }
            // The check reads more of these three (`check::Scope::{check_keyword, turn_with_rule}`).
            | KeywordEffect::ExtraTurn(_)
            | KeywordEffect::Ante(_)
            | KeywordEffect::Players(_)
            | KeywordEffect::NextTime(_)
            | KeywordEffect::Behold { .. }
            | KeywordEffect::CollectEvidenceX(_)
            | KeywordEffect::DiscardSharingNames { .. }
            | KeywordEffect::ManaOfMilledSymbols(_)
            | KeywordEffect::MayPlaneswalk(_)
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::ExileAndCollectEvidence { .. }
            | KeywordEffect::RemoveAllBut { .. }
            // The check reads its choices (`check::Scope::instruction`).
            | KeywordEffect::ModifyAtRandom(_)
            | KeywordEffect::ExcessToController { .. }
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::Combat(_)
            | KeywordEffect::Designation(_)
            | KeywordEffect::PutFromOutsideUnrevealed { .. } => Ok(()),
            KeywordEffect::CumulativeUpkeepAction(upkeep) => upkeep_limit(&upkeep.limit),
            KeywordEffect::WishUnrevealed { to, .. } => wished_to(*to),
            KeywordEffect::ExileOnResolve(_) => Err(crate::Malformed::NotYet(
                "a spell exiled as it resolves other than \"that spell\"",
            )),
            KeywordEffect::PhaseIn(_) => Err(crate::Malformed::NotYet(
                "a permanent phased in other than the one a delayed ability carries",
            )),
            KeywordEffect::NextResolveToHand { spells, from, .. } => {
                next_resolve::check(spells, *from)
            }
            KeywordEffect::ChooseRandomNumber { min, max } => {
                if *min <= *max {
                    Ok(())
                } else {
                    Err(crate::Malformed::NotYet("a random choice among no numbers"))
                }
            }
            KeywordEffect::FaceDown(effect) => effect.check(),
            KeywordEffect::NextSpell(effect) => effect.check(),
        }
    }
}

/// A card that a wish does not reveal goes where only its owner sees it: their hand or library.
const fn wished_to(to: Zone) -> Result<(), crate::Malformed> {
    if matches!(to, Zone::Hand | Zone::Library) {
        Ok(())
    } else {
        Err(crate::Malformed::NotYet(
            "a wish for a card that goes anywhere but a hand or a library",
        ))
    }
}

/// A cumulative upkeep of cards from one graveyard asks for at least one.
const fn upkeep_limit(limit: &super::UpkeepLimit) -> Result<(), crate::Malformed> {
    match limit {
        super::UpkeepLimit::CardsOfOneGraveyard(0) => {
            Err(crate::Malformed::NotYet("zero cards in upkeep limit"))
        }
        super::UpkeepLimit::None
        | super::UpkeepLimit::AnyOf(_)
        | super::UpkeepLimit::OnceEach(_)
        | super::UpkeepLimit::CardsOfOneGraveyard(_) => Ok(()),
    }
}

impl FaceDownEffect {
    /// What the definition check asks of the entry alone ([`KeywordEffect::check`]).
    pub(super) const fn check(&self) -> Result<(), crate::Malformed> {
        match self {
            // A permanent has one controller.
            FaceDownEffect::ReturnFaceDownUnder(
                _,
                Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
            )
            | FaceDownEffect::ReturnFaceDownTappedAs(
                _,
                Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                _,
            ) => Err(crate::Malformed::Under),
            FaceDownEffect::ReturnFaceDownTappedAs(_, _, way) => {
                if way.enter_together() {
                    way.check()
                } else {
                    Err(crate::Malformed::NotYet(
                        "a card returned manifested or cloaked and tapped",
                    ))
                }
            }
            FaceDownEffect::ExileFaceDown(_)
            | FaceDownEffect::ExileFaceDownLinked(_)
            | FaceDownEffect::ExileFaceDownSeenBy { .. }
            | FaceDownEffect::ExileFaceDownLinkedSeenBy { .. }
            | FaceDownEffect::CloakShuffled(_)
            | FaceDownEffect::CloakShuffledTapped(_)
            | FaceDownEffect::ManifestShuffled(_)
            | FaceDownEffect::ReturnFaceDown(_)
            | FaceDownEffect::ReturnFaceDownUnder(..)
            | FaceDownEffect::ReturnFaceDownLand { .. }
            | FaceDownEffect::MayCastCopyWithNotedName => Ok(()),
            FaceDownEffect::PutFaceDownWithNotedName { way, .. } => {
                if matches!(way, crate::FaceDownWay::CreatureWithAbilities(_)) {
                    way.check()
                } else {
                    Err(crate::Malformed::NotYet(
                        "a noted name on a permanent with no ability that reads it",
                    ))
                }
            }
            FaceDownEffect::TurnFaceDownAs(_, way) => {
                if way.enter_together() {
                    way.check()
                } else {
                    Err(crate::Malformed::NotYet(
                        "a permanent on the battlefield manifested or cloaked in place",
                    ))
                }
            }
        }
    }
}

impl NextSpellEffect {
    /// What the definition check asks of the entry alone ([`KeywordEffect::check`]).
    pub(super) const fn check(&self) -> Result<(), crate::Malformed> {
        match self {
            NextSpellEffect::NextSpellCantBeCountered(_)
            | NextSpellEffect::NextSpellFree(..)
            | NextSpellEffect::NextSpellHasStorm(..)
            | NextSpellEffect::NextSpellMayFlash(_)
            | NextSpellEffect::NextSpellReduction(_)
            | NextSpellEffect::NextSpellLifeCost
            | NextSpellEffect::NextCascadeFor(_) => Ok(()),
            NextSpellEffect::NextSpellCascade(spells) => next_resolve::check_cascade(spells),
            NextSpellEffect::NextSpellHas(..) | NextSpellEffect::NextSpellCostsLess(..) => {
                if self.started_rule().is_some() {
                    Ok(())
                } else {
                    Err(crate::Malformed::Rules)
                }
            }
        }
    }
}
