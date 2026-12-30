//! The expressions a [`KeywordEffect`] holds ([`Effect::operands`]).

use super::{KeywordEffect, UpkeepLimit};
#[cfg(doc)]
use crate::effect::Effect;
use crate::effect::{ByChoice, NextTime, Objects, Operands, Players};

impl KeywordEffect {
    /// The expressions it holds ([`Effect::operands`]).
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per kind of operand.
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
                | NextTime::SkipTurn(player)
                | NextTime::KeepTapped(player, _)
                | NextTime::KeepAllTapped(player, _),
            )
            | KeywordEffect::NextSpellCantBeCountered(player)
            | KeywordEffect::NextSpellHas(player, _)
            | KeywordEffect::NextSpellCostsLess(player, _)
            | KeywordEffect::CollectEvidenceX(player)
            | KeywordEffect::DiscardSharingNames { player, .. }
            | KeywordEffect::ManaOfMilledSymbols(player)
            | KeywordEffect::NextCascadeFor(player)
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
            )
            | KeywordEffect::ExileFaceDownSeenBy { cards, viewer }
            | KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer } => Operands {
                players: Some(viewer),
                objects: Some(cards),
                ..Operands::NONE
            },
            KeywordEffect::NextTime(NextTime::SkipUntaps { objects, .. }) => {
                Operands::of_objects(objects)
            }
            KeywordEffect::ShuffleIntoTop { card, count } => Operands {
                objects: Some(card),
                amount: Some(count),
                ..Operands::NONE
            },
            // The player who will control the permanents.
            KeywordEffect::ReturnFaceDownUnder(objects, under)
            | KeywordEffect::ReturnFaceDownTappedAs(objects, under, _) => Operands {
                others: Some(under),
                objects: Some(objects),
                ..Operands::NONE
            },
            KeywordEffect::ExileFaceDown(objects)
            | KeywordEffect::CopyEachAndOfferCast(objects)
            | KeywordEffect::PairedWith(objects)
            | KeywordEffect::ExileFaceDownLinked(objects)
            | KeywordEffect::ExileOnResolve(objects)
            | KeywordEffect::CloakShuffled(objects)
            | KeywordEffect::CloakShuffledTapped(objects)
            | KeywordEffect::ManifestShuffled(objects)
            | KeywordEffect::Detain(objects)
            | KeywordEffect::TurnFaceDownAs(objects, _)
            | KeywordEffect::NextTime(
                NextTime::AdaptAsBare(objects) | NextTime::ReturnAsYouUntap(objects),
            )
            | KeywordEffect::ReturnFaceDown(objects)
            | KeywordEffect::PutFaceDownWithNotedName { objects, .. }
            | KeywordEffect::ReturnFaceDownLand { cards: objects, .. }
            | KeywordEffect::BecomeRenowned(objects)
            | KeywordEffect::Pair { with: objects }
            | KeywordEffect::Suspect(objects)
            | KeywordEffect::ModifyAtRandom(ByChoice { objects, .. })
            | KeywordEffect::Unsuspect(objects)
            | KeywordEffect::Convert(objects)
            | KeywordEffect::PhaseIn(objects)
            | KeywordEffect::CombatOnly(objects)
            | KeywordEffect::ReturnConverted(objects)
            | KeywordEffect::Ungoad(objects)
            | KeywordEffect::RepeatDamageWatch(objects, _)
            | KeywordEffect::RemoveFromCombat(objects)
            | KeywordEffect::RemoveFromCombatUnblocking(objects)
            | KeywordEffect::SwapWhatTheyBlock(objects)
            | KeywordEffect::ReselectAttackedPlayer(objects)
            | KeywordEffect::ReselectAttackTarget {
                attackers: objects, ..
            }
            | KeywordEffect::MoveBlocker { blocker: objects }
            | KeywordEffect::MayMoveBlocker { blocker: objects }
            | KeywordEffect::ExchangeBlockers(objects)
            | KeywordEffect::GainSuspend(objects)
            | KeywordEffect::GainInExile(super::super::CardGrant { cards: objects, .. })
            | KeywordEffect::GrantSpellAbility(super::super::CardGrant {
                cards: objects, ..
            })
            | KeywordEffect::BecomeSaddled(objects)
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
            | KeywordEffect::MoveAttackers {
                attackers: objects,
                player,
            }
            | KeywordEffect::AttackAfterControl {
                creatures: objects,
                player,
            }
            | KeywordEffect::BecomeAttacking {
                objects,
                with: player,
            } => Operands {
                players: Some(player),
                objects: Some(objects),
                ..Operands::NONE
            },
            KeywordEffect::Clash { opponent } => Operands {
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
            | KeywordEffect::MayCastCopyWithNotedName
            | KeywordEffect::Paradigm
            | KeywordEffect::Myriad
            | KeywordEffect::DelayForCountersPut(_)
            | KeywordEffect::EndCombatPhase
            | KeywordEffect::Haunt
            | KeywordEffect::RemoveAllBut { .. }
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::GoadNamedHere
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
            KeywordEffect::WishUnrevealed { filter, .. } => Operands {
                players: Some(&Players::You),
                filter: Some(filter),
                ..Operands::NONE
            },
            KeywordEffect::NextSpellFree(player, free) => Operands {
                players: Some(player),
                filter: super::super::free_spells(free),
                ..Operands::NONE
            },
            KeywordEffect::NextSpellHasStorm(player, spells) => Operands {
                players: Some(player),
                filter: super::super::storm_spells(spells),
                ..Operands::NONE
            },
            KeywordEffect::NextSpellReduction(amount) => Operands {
                amount: Some(amount),
                ..Operands::NONE
            },
            KeywordEffect::NextSpellCascade(spells) => Operands {
                filter: Some(spells),
                ..Operands::NONE
            },
            KeywordEffect::NextSpellMayFlash(next) => Operands {
                players: Some(&next.players),
                filter: next.spells(),
                ..Operands::NONE
            },
            KeywordEffect::NextResolveToHand { player, spells, .. } => Operands {
                players: Some(player),
                filter: Some(spells),
                ..Operands::NONE
            },
            KeywordEffect::Behold { filter } | KeywordEffect::Champion { filter } => Operands {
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
        }
    }
}
