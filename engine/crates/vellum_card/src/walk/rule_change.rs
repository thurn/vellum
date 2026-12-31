//! Visiting the expressions inside a [`crate::RuleChange`].

use super::{Node, Visit};
use crate::{AbilitySources, Governed};

impl crate::RuleChange {
    pub fn walk(&self, visit: Visit) {
        self.players.walk(visit);
        match &self.what {
            Governed::SpellCosts { spells, change, .. } => {
                spells.walk(visit);
                change.walk(visit);
            }
            Governed::CastNamed(named) | Governed::PlayLandsNamed(named) => {
                if let Some(permanents) = named.permanents() {
                    permanents.walk(visit);
                }
            }
            Governed::PlayMatchingLands(lands) => lands.walk(visit),
            Governed::BlockAdditionalAmount(objects, amount)
            | Governed::CombatCostOnBy(objects, amount) => {
                objects.walk(visit);
                amount.walk(visit);
            }
            Governed::CastFromLibraryTopWithParts { spells, parts } => {
                spells.walk(visit);
                for part in *parts {
                    part.walk(visit);
                }
            }
            Governed::LinkedCast(linked) => {
                linked.filter.walk(visit);
                for part in linked.extra {
                    part.walk(visit);
                }
                if let Some(max) = linked.max {
                    max.walk(visit);
                }
            }
            Governed::CastTopWithCounter { spells, counter } => {
                spells.walk(visit);
                visit(Node::PlacedCounter(*counter));
            }
            Governed::CastFromGraveyard {
                spells,
                parts,
                enters_with,
            } => {
                spells.walk(visit);
                for part in *parts {
                    part.walk(visit);
                }
                if let Some(kind) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::PlayFromYourExile { cards, spells } => {
                cards.walk(visit);
                spells.walk(visit);
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => {
                spells.walk(visit);
                if let Some((kind, _)) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::CastOnceFromGraveyard {
                spells,
                enters_with,
                changed,
            } => {
                spells.walk(visit);
                for modification in *changed {
                    modification.walk(visit);
                }
                if let Some(kind) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::CastOneExiledWithThis(spells)
            | Governed::CastFromOwnGraveyardExiling(spells)
            | Governed::CastTopOfOwnGraveyardExiling(spells)
            | Governed::CastFromGraveyardForLife(spells)
            | Governed::CastFromAnyGraveyard { spells, .. } => spells.walk(visit),
            Governed::CastOnceFromGraveyardOf { player, filter } => {
                player.walk(visit);
                filter.walk(visit);
            }
            Governed::AttackLifeCost { defended, .. } => defended.walk(visit),
            Governed::AttackCostBy(amount)
            | Governed::AttackCostWithPlaneswalkersBy(amount)
            | Governed::AttackCostAnywhereBy(amount)
            | Governed::BlockCostBy(amount)
            | Governed::SpellXAtMost(amount)
            | Governed::SpellXIs(amount)
            | Governed::MaximumHandSize(
                crate::HandSize::SevenMinus(amount) | crate::HandSize::SetTo(amount),
            ) => amount.walk(visit),
            Governed::TriggersAgain { sources, cause, .. } => {
                if let Some(filter) = sources.filter() {
                    filter.walk(visit);
                }
                if let crate::TriggerSources::Object(objects) = sources {
                    objects.walk(visit);
                }
                if let Some(filter) = cause.filter() {
                    filter.walk(visit);
                }
            }
            Governed::EnteringCausesNoTriggersOf { entering, sources } => {
                entering.walk(visit);
                sources.walk(visit);
            }
            Governed::CastSpells(filter)
            | Governed::PlayMatchingLandsFrom { lands: filter, .. }
            | Governed::CastFromLibraryTop { spells: filter, .. }
            | Governed::CastFromLibraryTopOnceEachTurn { spells: filter }
            | Governed::PlayFromLibraryTopOnceEachTurn { cards: filter }
            | Governed::CastFromLibraryTopWithHaste(filter)
            | Governed::GraveyardKeyed { cards: filter, .. }
            | Governed::CastFromZone { spells: filter, .. }
            | Governed::Enter(filter)
            | Governed::EnterFromZone {
                objects: filter, ..
            }
            | Governed::SpellCap { spells: filter, .. }
            | Governed::PreventDamageBy { source: filter, .. }
            | Governed::DamageSourceIsColorless(filter)
            | Governed::SpendAsAnyColor(filter)
            | Governed::IgnoreOpponentHexproofFor(filter)
            | Governed::UntapAtMost {
                permanents: filter, ..
            }
            | Governed::EnteringCausesNoTriggers(filter)
            | Governed::DyingCausesNoTriggers(filter)
            | Governed::SpendAnyTypeToCast(filter)
            | Governed::SpendAsAnyColorToCast(filter)
            | Governed::PlayFromExile { cards: filter, .. }
            | Governed::CastFromExile { cards: filter, .. }
            | Governed::PlayFromExileOnceEachTurn { cards: filter, .. }
            | Governed::AlternativeCost { spells: filter, .. }
            | Governed::KeyedCost { spells: filter, .. }
            | Governed::GrantWarp { cards: filter, .. }
            | Governed::GrantEvoke { filter, .. }
            | Governed::GrantOffspring { spells: filter, .. }
            | Governed::GrantStickerKicker { spells: filter, .. }
            | Governed::CastFreeOnceEachTurn { spells: filter, .. }
            | Governed::LifeForManaValueOnce { spells: filter, .. }
            | Governed::CollectEvidenceInstead { spells: filter, .. }
            | Governed::GrantPayment { spells: filter, .. }
            | Governed::GrantCastAbility { spells: filter, .. } | Governed::GrantFirstCastAbility { spells: filter, .. }
            | Governed::GrantFirstCastKeyword { spells: filter, .. }
            | Governed::LifeForLess { spells: filter, .. }
            | Governed::CantTargetWhenCasting(filter)
            | Governed::GrantBlitzAtManaCost(filter)
            | Governed::GrantMadness(filter)
            | Governed::GrantRebound(filter)
            | Governed::GrantSplitSecond(filter)
            | Governed::GrantConspire(filter)
            | Governed::GrantConspireFrom { spells: filter, .. }
            | Governed::GrantCasualty { spells: filter, .. }
            | Governed::PayMoreForCounters { spells: filter, .. }
            | Governed::GrantReplicate(filter)
            | Governed::GrantReplicateCost { spells: filter, .. }
            | Governed::GrantEmerge { spells: filter }
            | Governed::PayManaValueInstead(filter) => {
                filter.walk(visit);
            }
            Governed::ReachAgainst(creatures, filter) => {
                creatures.walk(visit);
                filter.walk(visit);
            }
            Governed::BlockCostAgainst {
                blockers,
                attackers,
                cost,
            } => {
                blockers.walk(visit);
                attackers.walk(visit);
                cost.walk(visit);
            }
            Governed::AttackOrBlockCostPart(cost) => cost.walk(visit),
            Governed::AttackCostPart { creatures, cost } => {
                creatures.walk(visit);
                cost.walk(visit);
            }
            Governed::OfPermanents {
                permanents: objects,
                rule: crate::PermanentRule::AttachedOnlyTo(hosts),
            } => {
                objects.walk(visit);
                hosts.walk(visit);
            }
            Governed::ActivateLoyaltyAbilities(objects)
            | Governed::ActivateAbilitiesOf(objects)
            | Governed::Attack(objects)
            | Governed::Block(objects)
            | Governed::UntapInUntapStep(objects)
            | Governed::LegendRule(objects)
            | Governed::RemoveDamageInCleanup(objects)
            | Governed::BeSacrificed(objects)
            | Governed::Regenerate(objects)
            | Governed::PreventOrRedirectDamageTo(objects)
            | Governed::CantPhaseIn(objects)
            | Governed::CantPhaseOut(objects)
            | Governed::CantUntap(objects)
            | Governed::RemoveCounters { on: objects, .. }
            | Governed::BecomeSuspected(objects)
            | Governed::Crew(objects)
            | Governed::Transform(objects)
            | Governed::ManaAbilitiesCostLife { of: objects, .. }
            | Governed::UmbraArmor(objects)
            | Governed::TurnFaceUp(objects)
            | Governed::IgnoreHexproof(objects)
            | Governed::IgnoreShroud(objects)
            | Governed::BecomeEnchanted(objects)
            | Governed::GainControl(objects)
            | Governed::TriggerWard(objects)
            | Governed::BeAttacked(objects)
            | Governed::OfPermanents {
                permanents: objects,
                ..
            }
            | Governed::StationsWith {
                creatures: objects, ..
            }
            | Governed::CrewsWith {
                creatures: objects, ..
            }
            | Governed::StationsWithPowerTimes {
                creatures: objects, ..
            }
            | Governed::BlockAnyNumber(objects)
            | Governed::BlockAdditional(objects, _)
            | Governed::BlockThoughTapped(objects)
            | Governed::SpendAnyTypeToActivate(objects)
            | Governed::Counter(objects)
            | Governed::MustBlock(objects)
            | Governed::MustBeBlocked(objects)
            | Governed::BeBlocked(objects)
            | Governed::BlocksShadow(objects)
            | Governed::BlocksAsThoughShadow(objects)
            | Governed::BlockDespiteLandwalk(objects)
            | Governed::AttackDespiteDefender(objects)
            | Governed::AttackAsThoughHasty { creatures: objects, .. }
            | Governed::GoadedMatching(objects)
            | Governed::MustAttack(objects)
            | Governed::BlocksAnyIfAble(objects)
            | Governed::AttacksPlayerIfAble(objects)
            | Governed::PlayersCreaturesAttackPermanentIfAble(objects)
            | Governed::AttacksIfOthersAttack(objects)
            | Governed::AttacksOthersIfAble(objects)
            | Governed::OnlyAttacksAlone(objects)
            | Governed::AssignsCombatDamage {
                creatures: objects, ..
            }
            | Governed::Alone {
                creatures: objects, ..
            }
            | Governed::UnlessGreaterPower {
                creatures: objects, ..
            }
            | Governed::UnlessOthers {
                creatures: objects, ..
            }
            | Governed::OnlyTheseAttack(objects)
            | Governed::OnlyTheseBlock(objects)
            | Governed::AttackOrBlock(objects)
            | Governed::CombatCostOn(objects, _)
            | Governed::AttackCostOn(objects, _)
            | Governed::SpendColorAsAnyColor(_, objects)
            | Governed::AttackYouOrYourPlaneswalkers(objects)
            | Governed::AttackYouOrYourPermanents(objects)
            | Governed::AttackYou(objects)
            | Governed::AttackItsOwner(objects)
            | Governed::AttackItsOwnerOrPlaneswalkers(objects)
            | Governed::CastOncePerType(objects) => {
                objects.walk(visit);
            }
            Governed::AttackLimitAgainst(players, _) | Governed::AttackDespiteDefenderAgainst(players) => players.walk(visit),
            Governed::AttackPlayersOrPlaneswalkers(objects, players)
            | Governed::UntapDuringUntapStepOf { objects, players } => {
                objects.walk(visit);
                players.walk(visit);
            }
            Governed::DrawDuringDrawStepOf(players)
            | Governed::ChooseBlocks(players)
            | Governed::ChooseAttackers(players)
            | Governed::AttackPlayer(players)
            | Governed::CantAttackMatchingPlaneswalkers {
                attackers: players, ..
            } => {
                players.walk(visit);
            }
            Governed::BlockedBy { attackers, by } => {
                attackers.walk(visit);
                if let Some(filter) = by.filter() {
                    filter.walk(visit);
                }
            }
            Governed::MustBlockBy { attackers, blockers } => {
                attackers.walk(visit);
                blockers.walk(visit);
            }
            Governed::RequireBlock { attackers, blockers } => {
                attackers.walk(visit);
                blockers.walk(visit);
            }
            Governed::AttackingDoesntTap {
                creatures,
                while_untapped,
            } => {
                creatures.walk(visit);
                while_untapped.walk(visit);
            }
            Governed::BlocksIfAble {
                blockers: first,
                attackers: second,
            }
            | Governed::AttacksPermanentIfAble(first, second) => {
                first.walk(visit);
                second.walk(visit);
            }
            Governed::UnlessAlso {
                creatures, with, ..
            } => {
                creatures.walk(visit);
                with.walk(visit);
            }
            Governed::BlocksOnly {
                blockers,
                attackers,
            } => {
                blockers.walk(visit);
                attackers.walk(visit);
            }
            Governed::AllAttackIfAnyMatchingDoes(filter)
            | Governed::ActivateAbilities {
                sources: AbilitySources::Matching(filter) | AbilitySources::Others(filter),
                ..
            }
            | Governed::ActivateTapAbilities(
                AbilitySources::Matching(filter) | AbilitySources::Others(filter),
            )
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(
                AbilitySources::Matching(filter) | AbilitySources::Others(filter),
            ) => filter.walk(visit),
            Governed::ActivateAbilities {
                sources: AbilitySources::GraveyardMatching(filter),
                ..
            } => filter.walk(visit),
            Governed::AbilityCosts(crate::AbilityCost {
                sources, targeting, ..
            })
            | Governed::AbilityCostsBy {
                cost:
                    crate::AbilityCost {
                        sources, targeting, ..
                    },
                ..
            }
            | Governed::AbilityCostPart {
                cost:
                    crate::AbilityCost {
                        sources, targeting, ..
                    },
                ..
            } => {
                if let Governed::AbilityCostPart { part, .. } = &self.what {
                    part.walk(visit);
                }
                if let Governed::AbilityCostsBy { less, .. } = &self.what {
                    less.walk(visit);
                }
                if let AbilitySources::Matching(filter) | AbilitySources::Others(filter) = sources {
                    filter.walk(visit);
                } else if let AbilitySources::GraveyardMatching(filter) = sources {
                    filter.walk(visit);
                }
                if let Some(filter) = targeting {
                    filter.walk(visit);
                }
            }
            Governed::PlayerProtection(protection) => protection.walk(visit),
            Governed::CantBeTargetedByOpponents(objects)
            | Governed::CantTargetWithAbilities(objects)
            | Governed::MustTarget(objects) => objects.walk(visit),
            Governed::CantBeTargetedByOnly(objects, only)
            | Governed::CantBeTargetedByAbilities {
                objects,
                sources: only,
            } => {
                objects.walk(visit);
                only.walk(visit);
            }
            Governed::CantBeTargetedByOpponentsSpells { objects, spells }
            | Governed::CantBeTargetedByOpponentsAbilities {
                objects,
                sources: spells,
            }
            | Governed::CantBeTargetedBySpells { objects, spells }
            | Governed::CounterBy {
                objects,
                by: spells,
            }
            | Governed::TargetedBySource(objects, spells) => {
                objects.walk(visit);
                spells.walk(visit);
            }
            Governed::ActivateAbilities {
                sources: AbilitySources::Named(_) | AbilitySources::AttachedTo | AbilitySources::ChosenPermanent | AbilitySources::InZone(_) | AbilitySources::Any | AbilitySources::PowerUp,
                ..
            }
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            | Governed::ActivateTapAbilities(_)
            | Governed::CastExiledWithThis { .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::PlayLinkedOneSpellPerTurn
            | Governed::PlayExiledWithThis
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::PlayOwnedExiledWithThis
            | Governed::PlayOwnExiledWithThis
            | Governed::OneForeignCastFromLinkedExile
            | Governed::LinkedPlayOnOwnTurn
            | Governed::PlayOwnExiledThisTurn
            | Governed::LookAtExiledWithThis
            | Governed::Player(_)
            | Governed::LoyaltyCosts(_)
            | Governed::MorphCost(_)
            | Governed::ExtraLoyaltyActivations(_)
            | Governed::ExtraPowerUpActivations(_)
            | Governed::ExtraDevotion(_)
            | Governed::CounterAny
            | Governed::TargetGraveyardCards
            | Governed::TargetWithSpellsOrActivated
            | Governed::TapOthersLandsForMana
            | Governed::CantSearchLibraryByOpponents
            | Governed::SearchLibraries
            | Governed::ControlSearchAndExileFound
            | Governed::UntapOnlyChosenType(_)
            | Governed::BlockSameSector
            | Governed::BlockDespite(_)
            | Governed::CycleCards
            | Governed::MayVoteAgain
            | Governed::VotesAgain
            | Governed::ChooseVotes
            | Governed::EchoCostZero
            | Governed::LandDuringCascade
            | Governed::CountedAsNamedBySpell { .. }
            | Governed::Ignored
            | Governed::EndedFor(_)
            | Governed::SpendAnyTypeForOneSpell
            | Governed::SpendAsAnyColorForAnything
            | Governed::SpendOnlyAs { .. }
            | Governed::SpendColorAsColor { .. }
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantCauseSacrifice
            | Governed::ProtectTokensFromOwnTriggers
            | Governed::IgnoreOpponentHexproof
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::PlayerBeAttacked
            | Governed::LifeForMana(_)
            | Governed::PayLifeForMana { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ForbidLifeAndCreatureSacrifice
            | Governed::PreventDamage { .. }
            | Governed::TakeStep(_)
            | Governed::TakePhase(_)
            | Governed::Goaded
            | Governed::CannotRepeatDefender
            | Governed::Equip(_)
            | Governed::CombatLimit { .. }
            | Governed::GetCounters(_)
            | Governed::GetAnyCounters
            | Governed::VentureCap(_)
            | Governed::MustAttackYouOrPlaneswalkers
            | Governed::AtLeastOneAttacker
            | Governed::AttackTaxPerCounter
            | Governed::WalkerAttackTax(_)
            | Governed::AttackNearest(_)
            | Governed::AttackHighestLifeOpponent
            | Governed::AllAttackIfAnyDoes
            | Governed::AllAttackIfThisDoes
            | Governed::PlayersCreaturesAttackYouIfAble
            | Governed::AttackEachOther
            | Governed::AttackerChoosesBlocks
            | Governed::BlocksByRandomPiles
            | Governed::MoreSpellsThisTurn(_)
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::BlockCost(_)
            | Governed::MaximumHandSize(crate::HandSize::Plus(_) | crate::HandSize::Set(_))
            | Governed::ExtraLandPlays(_)
            | Governed::PlayLands
            | Governed::PayLifeFromLibrary
            | Governed::PlayLandsFrom(_)
            | Governed::PlayFromZone { .. }
            | Governed::PlotFromLibraryTop
            | Governed::PlayOtherGraveyardsAsYours
            | Governed::PlayFromHandOf { .. }
            | Governed::PlayOpponentLibraryTop { .. }
            // The check accepts only fixed amounts, which hold nothing to visit.
            | Governed::UnlockCosts(_) => {}
        }
    }
}
