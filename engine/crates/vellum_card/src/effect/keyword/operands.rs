//! The expressions a [`KeywordEffect`] holds ([`Effect::operands`]).

use super::{
    CombatEffect, DesignationEffect, FaceDownEffect, KeywordEffect, NextSpellEffect, UpkeepLimit,
};
#[cfg(doc)]
use crate::effect::Effect;
use crate::effect::{ByChoice, NextTime, Objects, Operands, Players};

impl KeywordEffect {
    /// The expressions it holds ([`Effect::operands`]).
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            KeywordEffect::Ante(ante) => ante.operands(),
            KeywordEffect::Players(effect) => effect.operands(),
            KeywordEffect::Learn(player)
            | KeywordEffect::ExtraTurn(super::super::ExtraTurn { player, .. })
            | KeywordEffect::NextTime(
                NextTime::SkipUntapStep(player)
                | NextTime::SkipDrawStep(player)
                | NextTime::SkipPhase(player, _)
| NextTime::SkipPhaseThisTurn(player, _)
                | NextTime::SkipTurn(player)
                | NextTime::KeepTapped(player, _)
                | NextTime::KeepAllTapped(player, _),
            )
            | KeywordEffect::CollectEvidenceX(player)
            | KeywordEffect::DiscardSharingNames { player, .. }
            | KeywordEffect::ManaOfMilledSymbols(player)
            | KeywordEffect::MayPlaneswalk(player)
            | KeywordEffect::Investigate { player, .. }
            | KeywordEffect::Recruit { player, .. }
            | KeywordEffect::Populate { player }
            | KeywordEffect::PopulateArriving { player, .. } => Operands {
                players: Some(player),
                ..Operands::NONE
            },
            KeywordEffect::Bolster { player, count }
            | KeywordEffect::Blight { player, count }
            | KeywordEffect::Incubate { player, count, .. } => Operands {
                players: Some(player),
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::EmpowerJace(count) => Operands {
                players: Some(&Players::You),
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::InvestigateTimes { player, times, .. } => Operands {
                players: Some(player),
                amount: Some(times),
                ..Operands::NONE
            },
            KeywordEffect::NextTime(
                NextTime::TapAndSkipUntapOf {
                    objects: cards,
                    player: viewer,
                }
                | NextTime::SkipUntapOf {
                    objects: cards,
                    player: viewer,
                },
            ) => Operands {
                players: Some(viewer),
                objects: Some(cards),
                ..Operands::NONE
            },
            KeywordEffect::NextTime(NextTime::SkipUntaps { objects, .. }) => {
                Operands::of_objects(objects)
            }
            KeywordEffect::BuryThoseRestOnTop { among } => Operands::of_objects(among),
            KeywordEffect::ShuffleIntoTop { card, count } => Operands {
                objects: Some(card),
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::CopyEachAndOfferCast(objects)
            | KeywordEffect::PairedWith(objects)
            | KeywordEffect::ExileOnResolve(objects)
            | KeywordEffect::NextTime(
                NextTime::AdaptAsBare(objects) | NextTime::ReturnAsYouUntap(objects) | NextTime::SurviveDestruction(objects),
            )
            | KeywordEffect::Pair { with: objects }
            | KeywordEffect::ModifyAtRandom(ByChoice { objects, .. })
            | KeywordEffect::Convert(objects)
            | KeywordEffect::PhaseIn(objects)
            | KeywordEffect::PhaseOutUntilVisitRoll { objects, .. }
            | KeywordEffect::CombatOnly(objects)
            | KeywordEffect::ReturnConverted(objects)
            | KeywordEffect::RepeatDamageWatch(objects, _)
            | KeywordEffect::GainSuspend(objects)
            | KeywordEffect::GainInExile(super::super::CardGrant { cards: objects, .. })
            | KeywordEffect::GrantSpellAbility(super::super::CardGrant {
                cards: objects, ..
            })
            | KeywordEffect::CantBeCountered(objects)
            | KeywordEffect::ExileAndCollectEvidence { card: objects, .. } => Operands {
                objects: Some(objects),
                ..Operands::NONE
            },
            KeywordEffect::LinkExiled { cards, to }
            | KeywordEffect::MoveAllCounters { from: cards, to }
            | KeywordEffect::MoveAllCountersOfKind {
                from: cards, to, ..
            }
            | KeywordEffect::CopyKeywordCounters {
                from: cards, to, ..
            } => Operands {
                objects: Some(cards),
                to: Some(to),
                ..Operands::NONE
            },
            KeywordEffect::MoveCounters {
                from, to, count, ..
            } => Operands {
                objects: Some(from),
                to: Some(to),
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::DigBothAndFight { opponent, .. } => Operands {
                players: Some(opponent),
                ..Operands::NONE
            },
            KeywordEffect::Connive { objects, count }
            | KeywordEffect::ExcessToController {
                to: objects,
                amount: count,
            }
            | KeywordEffect::Endure { objects, count, .. } => Operands {
                objects: Some(objects),
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::DestroyThenDamageByPower { objects, player }
            | KeywordEffect::RememberPlayer { objects, player } => Operands {
                players: Some(player),
                objects: Some(objects),
                ..Operands::NONE
            },
            KeywordEffect::Clash { opponent }
            | KeywordEffect::DoublingFlips { opponent, .. } => Operands {
                others: Some(opponent),
                ..Operands::NONE
            },
            KeywordEffect::Fabricate { .. }
            | KeywordEffect::ChooseRandomNumber { .. }
            | KeywordEffect::ChangeLoyalty(_)
            | KeywordEffect::Exploit
            | KeywordEffect::Echo
            | KeywordEffect::Recover
            | KeywordEffect::LookAgainForLife { .. }
            | KeywordEffect::Harness
            | KeywordEffect::NoteManaSpent
            | KeywordEffect::NoteManaAmountSpent
            | KeywordEffect::ReflectPrevented
            | KeywordEffect::IgnoreThis
            | KeywordEffect::MayPayToEnd(_)
            | KeywordEffect::Cipher
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::Haunt
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::ChaosEnsues
            | KeywordEffect::RollPlanarDie
            // Its instructions hold their own.
            | KeywordEffect::NextTime(NextTime::LoseGame { .. }) => Operands::NONE,
            KeywordEffect::FightPairedTokens { against, .. } => Operands::of_objects(against),
            KeywordEffect::ExileAndGrantCombatCast { cards, host } => Operands {
                objects: Some(cards),
                to: Some(host),
                ..Operands::NONE
            },
            KeywordEffect::Mobilize { count, .. } => Operands {
                amount: Some(count),
                ..Operands::NONE
            },
            KeywordEffect::MillUntil {
                player,
                filter,
                most,
            } => Operands {
                players: Some(player),
                filter: Some(filter),
                amount: Some(most),
                ..Operands::NONE
            },
            KeywordEffect::RememberSacrificedOnSpell => Operands {
                objects: Some(&Objects::Sacrificed),
                ..Operands::NONE
            },
            KeywordEffect::NoteNumberOnSpell(amount) => Operands {
                amount: Some(amount),
                ..Operands::NONE
            },
            KeywordEffect::ChooseSector => Operands {
                players: Some(&Players::You),
                ..Operands::NONE
            },
            KeywordEffect::AuraSwap => Operands {
                players: Some(&Players::You),
                filter: Some(&KeywordEffect::AURA_CARD),
                ..Operands::NONE
            },
            KeywordEffect::WishUnrevealed { filter, .. }
            | KeywordEffect::PutFromOutsideUnrevealed { filter } => Operands {
                players: Some(&Players::You),
                filter: Some(filter),
                ..Operands::NONE
            },
            KeywordEffect::NextResolveToHand { player, spells, .. } => Operands {
                players: Some(player),
                filter: Some(spells),
                ..Operands::NONE
            },
            KeywordEffect::Behold { filter }
            | KeywordEffect::PhaseSwap { filter }
            | KeywordEffect::Champion { filter } => Operands {
                filter: Some(filter),
                ..Operands::NONE
            },
            KeywordEffect::CreateAttached { player, to, .. } => Operands {
                players: Some(player),
                objects: Some(to),
                ..Operands::NONE
            },
            KeywordEffect::CumulativeUpkeepAction(upkeep) => match &upkeep.limit {
                UpkeepLimit::AnyOf(objects) | UpkeepLimit::OnceEach(objects) => Operands {
                    objects: Some(objects),
                    ..Operands::NONE
                },
                UpkeepLimit::None | UpkeepLimit::CardsOfOneGraveyard(_) => Operands::NONE,
            },
            KeywordEffect::FaceDown(effect) => effect.operands(),
            KeywordEffect::Combat(effect) => effect.operands(),
            KeywordEffect::NextSpell(effect) => effect.operands(),
            KeywordEffect::Designation(effect) => effect.operands(),
        }
    }
}

impl FaceDownEffect {
    /// The expressions it holds ([`KeywordEffect::operands`]).
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            FaceDownEffect::ExileFaceDownSeenBy { cards, viewer }
            | FaceDownEffect::ExileFaceDownLinkedSeenBy { cards, viewer } => Operands {
                players: Some(viewer),
                objects: Some(cards),
                ..Operands::NONE
            },
            // The player who will control the permanents.
            FaceDownEffect::ReturnFaceDownUnder(objects, under)
            | FaceDownEffect::ReturnFaceDownTappedAs(objects, under, _) => Operands {
                others: Some(under),
                objects: Some(objects),
                ..Operands::NONE
            },
            FaceDownEffect::ExileFaceDown(objects)
            | FaceDownEffect::ExileFaceDownLinked(objects)
            | FaceDownEffect::CloakShuffled(objects)
            | FaceDownEffect::CloakShuffledTapped(objects)
            | FaceDownEffect::ManifestShuffled(objects)
            | FaceDownEffect::TurnFaceDownAs(objects, _)
            | FaceDownEffect::ReturnFaceDown(objects)
            | FaceDownEffect::PutFaceDownWithNotedName { objects, .. }
            | FaceDownEffect::ReturnFaceDownLand { cards: objects, .. } => Operands {
                objects: Some(objects),
                ..Operands::NONE
            },
            FaceDownEffect::MayCastCopyWithNotedName => Operands::NONE,
        }
    }
}

impl CombatEffect {
    /// The expressions it holds ([`KeywordEffect::operands`]).
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            CombatEffect::RemoveFromCombat(objects)
            | CombatEffect::RemoveFromCombatUnblocking(objects)
            | CombatEffect::SwapWhatTheyBlock(objects)
            | CombatEffect::ReselectAttackedPlayer(objects)
            | CombatEffect::ReselectAttackTarget {
                attackers: objects, ..
            }
            | CombatEffect::MoveBlocker { blocker: objects }
            | CombatEffect::MayMoveBlocker { blocker: objects }
            | CombatEffect::ExchangeBlockers(objects) => Operands {
                objects: Some(objects),
                ..Operands::NONE
            },
            CombatEffect::MoveAttackers {
                attackers: objects,
                player,
            }
            | CombatEffect::AttackAfterControl {
                creatures: objects,
                player,
            }
            | CombatEffect::BecomeAttacking {
                objects,
                with: player,
            } => Operands {
                players: Some(player),
                objects: Some(objects),
                ..Operands::NONE
            },
            CombatEffect::EndCombatPhase | CombatEffect::PhasesAfterFirst(_) => Operands::NONE,
        }
    }
}

impl NextSpellEffect {
    /// The expressions it holds ([`KeywordEffect::operands`]).
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            NextSpellEffect::NextSpellCantBeCountered(player)
            | NextSpellEffect::NextSpellHas(player, _)
            | NextSpellEffect::NextSpellCostsLess(player, _)
            | NextSpellEffect::NextCascadeFor(player) => Operands {
                players: Some(player),
                ..Operands::NONE
            },
            NextSpellEffect::NextSpellLifeCost => Operands::NONE,
            NextSpellEffect::NextSpellFree(player, free) => Operands {
                players: Some(player),
                filter: super::super::free_spells(free),
                ..Operands::NONE
            },
            NextSpellEffect::NextSpellHasStorm(player, spells) => Operands {
                players: Some(player),
                filter: super::super::storm_spells(spells),
                ..Operands::NONE
            },
            NextSpellEffect::NextSpellReduction(amount) => Operands {
                amount: Some(amount),
                ..Operands::NONE
            },
            NextSpellEffect::NextSpellCascade(spells) => Operands {
                filter: Some(spells),
                ..Operands::NONE
            },
            NextSpellEffect::NextSpellMayFlash(next) => Operands {
                players: Some(&next.players),
                filter: next.spells(),
                ..Operands::NONE
            },
        }
    }
}

impl DesignationEffect {
    /// The expressions it holds ([`KeywordEffect::operands`]).
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            DesignationEffect::Detain(objects)
            | DesignationEffect::BecomeRenowned(objects)
            | DesignationEffect::Suspect(objects)
            | DesignationEffect::Unsuspect(objects)
            | DesignationEffect::Ungoad(objects)
            | DesignationEffect::BecomeSaddled(objects) => Operands {
                objects: Some(objects),
                ..Operands::NONE
            },
            DesignationEffect::GoadNamedHere => Operands::NONE,
        }
    }
}
