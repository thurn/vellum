//! Wording for combat rules, including requirements to attack or block.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{mana_text, plural};
use super::clauses::{combat_limit, creatures_numbering, limit_of};
use super::requirements;
use crate::ManaCost;
use crate::continuous::{Duration, Governed, RuleChange};
use crate::cost::CostAction;
use crate::effect::{Amount, Objects};
use crate::filter::Filter;
use crate::{Keywords, Players, Types, Zone};

impl Ctx {
    /// A combat requirement, restriction or cost to attack, said of the creatures it is about
    /// or, of a cost to attack, of the players `who` it protects: "All creatures able to block
    /// this creature do so.", "No more than one creature can attack each combat."
    pub(super) fn combat_rule(&mut self, what: Governed, who: &str) -> String {
        match what {
            Governed::MustBlock(objects) => {
                let attackers = self.objects(objects);
                format!("all creatures able to block {attackers} do so")
            }
            Governed::RequireBlock {
                attackers,
                blockers,
            } => {
                let attacker = self.objects(attackers);
                let blocker = self.one_of(*blockers);
                format!("{attacker} must be blocked by {blocker} if able")
            }
            Governed::MustBlockBy {
                attackers,
                blockers,
            } => {
                let blockers = self.creatures_matching(*blockers);
                let attackers = self.objects(attackers);
                format!("all {blockers} able to block {attackers} do so")
            }
            Governed::MustBeBlocked(objects) => {
                format!("{} must be blocked if able", self.objects(objects))
            }
            Governed::BeBlocked(objects) => {
                let attackers = self.banned_creatures(objects);
                format!("{attackers} can't be blocked")
            }
            Governed::BlockedBy { attackers, by } => self.blocking_restriction(attackers, by, ""),
            Governed::AssignsCombatDamage { creatures, by } => {
                self.damage_assignment(creatures, by, "")
            }
            Governed::BlocksOnly {
                blockers,
                attackers,
            } => {
                // "Creatures with flying can block only ...", with no "all".
                let blockers = if let Objects::All { zone, filter } = blockers {
                    self.every_object(zone, filter, true)
                } else {
                    self.objects(blockers)
                };
                if *attackers == Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS {
                    return format!(
                        "{blockers} can't block creatures with power equal to or greater than the \
                         {blockers}'s toughness"
                    );
                }
                // "Can't block [quality]" is blocking only the creatures without it.
                if let Filter::Not(Filter::SubtypeWord(word)) = *attackers {
                    let those = plural(word.read(&self.words).name());
                    format!("{blockers} can't block {those}")
                } else if let Filter::Not(others) = *attackers {
                    let others = self.creatures_matching(*others);
                    format!("{blockers} can't block {others}")
                } else {
                    let attackers = self.creatures_matching(*attackers);
                    format!("{blockers} can block only {attackers}")
                }
            }
            Governed::ReachAgainst(objects, attackers) => {
                let they = if self.is_plural(objects) {
                    "they"
                } else {
                    "it"
                };
                // "Dragons", not "Dragon creatures".
                let attackers = if let Filter::SubtypeWord(word) = *attackers {
                    plural(word.read(&self.words).name())
                } else {
                    self.creatures_matching(*attackers)
                };
                let blockers = self.objects(objects);
                format!("{blockers} can block {attackers} as though {they} had reach")
            }
            Governed::BlocksShadow(objects) => {
                let blockers = self.objects(objects);
                format!(
                    "{blockers} can block creatures with shadow as though they didn't have shadow"
                )
            }
            Governed::BlockThoughTapped(objects) => {
                let blockers = self.objects(objects);
                // "Tapped creatures you control", not "tapped all creatures you control".
                let blockers = blockers.strip_prefix("all ").unwrap_or(&blockers);
                format!("tapped {blockers} can block as though they were untapped")
            }
            Governed::BlocksAsThoughShadow(objects) => {
                let blockers = self.objects(objects);
                format!(
                    "{blockers} can block creatures with shadow as though {blockers} had shadow"
                )
            }
            Governed::BlockDespiteLandwalk(objects) => {
                let blockers = self.objects(objects);
                // Where every creature can, the card names only what can be blocked.
                if blockers == "all creatures" {
                    "creatures with landwalk abilities can be blocked as though they didn't have \
                     those abilities"
                        .to_owned()
                } else {
                    format!(
                        "{blockers} can block creatures with landwalk abilities as though they \
                         didn't have those abilities"
                    )
                }
            }
            Governed::BlockDespite(walks) => {
                let named: Vec<String> = Keywords::LANDWALK
                    .iter()
                    .filter(|&&(walk, _)| self.words.landwalk(walks).contains(walk))
                    .map(|(_, land)| format!("{}walk", land.name().to_lowercase()))
                    .collect();
                let named = named.join(" or ");
                format!("creatures with {named} can be blocked as though they didn't have {named}")
            }
            Governed::AttackDespiteDefender(objects) => self.attack_despite_defender(objects, ""),
            Governed::AttackAsThoughHasty {
                creatures,
                defenders,
            } => self.attack_as_though_hasty(creatures, defenders),
            Governed::AttackDespiteDefenderAgainst(players) => {
                let this = self.objects(Objects::This);
                let who = self.player(players);
                format!("{this} can attack {who} as though it didn't have defender")
            }
            Governed::MustAttack(objects) => self.attacks_if_able(objects, "each combat"),
            Governed::BlocksAnyIfAble(objects) => self.blocks_any_if_able(objects, "each combat"),
            what @ Governed::BlocksIfAble { .. } => self.blocks_if_able(what),
            Governed::AttacksPlayerIfAble(objects) => self.attacks_players(objects, who),
            Governed::AttacksPermanentIfAble(objects, attacked) => {
                let attacked = self.objects(attacked);
                self.attacks_if_able(objects, &attacked)
            }
            Governed::PlayersCreaturesAttackPermanentIfAble(attacked) => {
                let attacked = self.objects(attacked);
                format!("creatures {who} controls attack {attacked} if able")
            }
            Governed::PlayersCreaturesAttackYouIfAble => {
                format!("creatures {who} controls attack you if able")
            }
            Governed::AttackEachOther => format!(
                "choose {who}. Each creature they control attacks the other chosen player each \
                 combat if able"
            ),
            Governed::AttacksOthersIfAble(objects) => self.attacks_others(objects, who),
            Governed::MustAttackYouOrPlaneswalkers => requirements::must_attack_you(who),
            Governed::AtLeastOneAttacker => requirements::must_attack_with_one(who),
            Governed::AllAttackIfAnyDoes => requirements::all_attack_if_any_does().to_owned(),
            Governed::AllAttackIfAnyMatchingDoes(filter) => self.all_attack_if_any_matching(filter),
            Governed::AllAttackIfThisDoes => {
                let this = self.objects(Objects::This);
                format!("if {this} attacks, all creatures {who} control attack if able")
            }
            Governed::AttacksIfOthersAttack(objects) => {
                let also = self.objects(objects);
                format!("if a creature you control attacks, {also} also attacks if able")
            }
            // Only "goad [objects]" starts it, which says it so ([`Self::goad`]).
            Governed::GoadedMatching(objects) => self.goaded(objects),
            Governed::Goaded => "goaded creatures attack each combat if able and attack a player \
                                 other than the goading player if able"
                .to_owned(),
            Governed::Alone {
                attack,
                block,
                creatures,
            } => {
                let verbs = match (attack, block) {
                    (true, true) => "attack or block",
                    (true, false) => "attack",
                    (false, true) => "block",
                    (false, false) => "do nothing",
                };
                format!("{} can't {verbs} alone", self.objects(creatures))
            }
            Governed::UnlessGreaterPower {
                attack,
                block,
                creatures,
            } => {
                let subject = self.objects(creatures);
                match (attack, block) {
                    (true, true) => {
                        let mut chars = subject.chars();
                        let cap = match chars.next() {
                            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                            None => String::new(),
                        };
                        format!(
                            "{subject} can't attack unless a creature with greater power also \
                             attacks.\n{cap} can't block unless a creature with greater power \
                             also blocks"
                        )
                    }
                    (true, false) => format!(
                        "{subject} can't attack unless a creature with greater power also attacks"
                    ),
                    (false, true) => format!(
                        "{subject} can't block unless a creature with greater power also blocks"
                    ),
                    (false, false) => format!("{subject} can do nothing"),
                }
            }
            Governed::UnlessOthers {
                attack,
                block,
                creatures,
                others,
            } => {
                let subject = self.objects(creatures);
                requirements::unless_others(&subject, (attack, block), others)
            }
            Governed::UnlessAlso {
                attack,
                block,
                creatures,
                with,
            } => {
                let subject = self.objects(creatures);
                let kind = Kind::Permanent;
                let other = self.noun(with, kind).indefinite(kind);
                requirements::unless_also(&subject, (attack, block), &other)
            }
            Governed::OnlyTheseAttack(creatures) => {
                format!("only {} can attack", self.objects(creatures))
            }
            Governed::OnlyTheseBlock(creatures) => {
                format!("only {} can block", self.objects(creatures))
            }
            Governed::OnlyAttacksAlone(creatures) => {
                format!("{} can only attack alone", self.objects(creatures))
            }
            Governed::CombatLimit {
                attackers,
                blockers,
            } if who != "each player" => limit_of(who, attackers, blockers),
            Governed::CombatLimit {
                attackers,
                blockers,
            } => combat_limit(attackers, blockers),
            Governed::AttackLimitAgainst(players, most) => {
                let whom = self.player(players);
                format!(
                    "no more than {} can attack {whom} each combat",
                    creatures_numbering(most)
                )
            }
            // Of the attackers, not of the players they would attack.
            Governed::AttackCost(cost) => {
                format!(
                    "creatures can't attack {who} unless their controller pays {} for each \
                     creature they control that's attacking {who}",
                    mana_text(cost)
                )
            }
            Governed::AttackCostBy(&amount) => format!(
                "creatures can't attack {who} unless their controller pays {{X}} for each \
                 creature they control that's attacking {who}, where X is {}",
                self.amount(amount)
            ),
            Governed::AttackCostWithPlaneswalkers(cost) => format!(
                "creatures can't attack {who} or planeswalkers {who} control unless their \
                 controller pays {} for each of those creatures",
                mana_text(cost)
            ),
            Governed::AttackCostWithPlaneswalkersBy(&amount) => format!(
                "creatures can't attack {who} or planeswalkers {who} control unless their \
                 controller pays {{X}} for each of those creatures, where X is {}",
                self.amount(amount)
            ),
            // Of every player's creatures, so it names no player.
            Governed::AttackCostAnywhereBy(&amount) => {
                let cost = match amount {
                    Amount::X => "{X}".to_owned(),
                    amount => format!("{{X}}, where X is {},", self.amount(amount)),
                };
                format!(
                    "creatures can't attack unless their controller pays {cost} for each attacking \
                     creature they control"
                )
            }
            Governed::AttackTaxPerCounter => format!(
                "each creature with one or more counters on it can't attack {who} or planeswalkers \
                 {who} control unless its controller pays {{X}}, where X is the number of counters \
                 on that creature"
            ),
            Governed::WalkerAttackTax(cost) => format!(
                "creatures can't attack planeswalkers {who} control unless their controller pays \
                 {} for each creature they control that's attacking a planeswalker {who} control",
                mana_text(ManaCost::generic(cost))
            ),
            Governed::AttackLifeCost { defended, life } => format!(
                "creatures can't attack {who} or {} unless their controller pays {life} life for \
                 each of those creatures",
                self.objects(defended).trim_start_matches("all ")
            ),
            Governed::AttackNearest(direction) => nearest_only(who, direction.way()),
            Governed::AttackHighestLifeOpponent => format!(
                "{} attacks an opponent with the most life among your opponents each combat if able",
                self.objects(Objects::This)
            ),
            // "This creature can't attack unless you return an enchantment you control to its
            // owner's hand."
            Governed::AttackCostPart { creatures, cost } => {
                let creatures = self.objects(creatures);
                let paid = self.cost_part(*cost).unwrap_or_default();
                // A cost on every player's creatures is each attacker's controller's to pay.
                match (
                    creatures.strip_prefix("all "),
                    paid.strip_prefix("sacrifice "),
                ) {
                    (Some(kind), Some(what)) => {
                        let one = kind.strip_suffix('s').unwrap_or(kind);
                        format!(
                            "{kind} can't attack unless their controller sacrifices {what} of \
                             their choice for each {one} they control that's attacking"
                        )
                    }
                    _ => format!("{creatures} can't attack unless you {paid}"),
                }
            }
            // "This creature can't attack or block unless you tap an untapped creature you control
            // not declared as an attacking or blocking creature this combat."
            Governed::AttackOrBlockCostPart(cost) => {
                let creature = self.objects(Objects::This);
                let paid = self.cost_part(*cost).unwrap_or_default();
                let undeclared = if matches!(cost.paid_to_attack(), Some((CostAction::Tap, _))) {
                    " not declared as an attacking or blocking creature this combat"
                } else {
                    ""
                };
                format!("{creature} can't attack or block unless you {paid}{undeclared}")
            }
            // Of every player's creatures, so it names no player.
            Governed::BlockCost(cost) => format!(
                "creatures can't block unless their controller pays {} for each of those creatures",
                mana_text(cost)
            ),
            Governed::BlockCostAgainst {
                blockers,
                attackers,
                cost,
            } => self.cost_to_block(blockers, *attackers, *cost),
            Governed::AttackCostOn(objects, cost) => format!(
                "{} can't attack unless {} {}",
                self.objects(objects),
                if objects == Objects::This {
                    "you pay"
                } else {
                    "its controller pays"
                },
                mana_text(cost)
            ),
            Governed::BlockCostBy(&amount) => {
                let x = if amount == Amount::X {
                    String::new()
                } else {
                    format!(", where X is {}", self.amount(amount))
                };
                format!(
                    "creatures can't block unless their controller pays {{X}} for each blocking \
                     creature they control{x}"
                )
            }
            Governed::CombatCostOn(objects, cost) => format!(
                "{} can't attack or block unless {} {}",
                self.objects(objects),
                if objects == Objects::This {
                    "you pay"
                } else {
                    "its controller pays"
                },
                mana_text(cost)
            ),
            // "This creature can't attack or block unless you pay {1} for each +1/+1 counter on it."
            Governed::CombatCostOnBy(objects, &amount) => {
                let creature = self.objects(objects);
                let pays = if objects == Objects::This {
                    "you pay"
                } else {
                    "its controller pays"
                };
                match amount {
                    Amount::Count(&counted) => format!(
                        "{creature} can't attack or block unless {pays} {{1}} for each {}",
                        self.one_of_counted(counted)
                    ),
                    Amount::Counters(on, kind) if on == objects => format!(
                        "{creature} can't attack or block unless {pays} {{1}} for each {} \
                         counter on it",
                        kind.name()
                    ),
                    _ => format!(
                        "{creature} can't attack or block unless {pays} {{X}}, where X is {}",
                        self.amount(amount)
                    ),
                }
            }
            Governed::ChooseBlocks(chooser) => self.chooses_blocks(chooser),
            Governed::AttackerChoosesBlocks => {
                "the attacking player chooses how each creature blocks each combat".to_owned()
            }
            Governed::BlocksByRandomPiles => super::requirements::RANDOM_PILES.to_owned(),
            Governed::ChooseAttackers(chooser) => self.chooses_which(chooser, "attack"),
            Governed::SpellCap { .. }
            | Governed::CastSpells(_)
            | Governed::CastNamed(_)
            | Governed::CastFromZone { .. }
            | Governed::PlayFromZone { .. }
            | Governed::Enter(_)
            | Governed::EnterFromZone { .. }
            | Governed::TakeStep(_)
            | Governed::TakePhase(_)
            | Governed::ActivateLoyaltyAbilities(_)
            | Governed::Block(_)
            | Governed::UntapInUntapStep(_)
            | Governed::BlockAnyNumber(_)
            | Governed::BlockAdditional(..)
            | Governed::BlockAdditionalAmount(..)
            | Governed::Attack(_)
            | Governed::AttackOrBlock(_)
            | Governed::AttackYouOrYourPlaneswalkers(_)
            | Governed::AttackYouOrYourPermanents(_)
            | Governed::AttackPlayersOrPlaneswalkers(..)
            | Governed::AttackYou(_)
            | Governed::AttackItsOwner(_)
            | Governed::AttackItsOwnerOrPlaneswalkers(_)
            | Governed::CannotRepeatDefender
            | Governed::ActivateAbilities { .. }
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            | Governed::ActivateTapAbilities(_)
            | Governed::ActivateAbilitiesOf(_)
            | Governed::Counter(_)
            | Governed::CounterBy { .. }
            | Governed::CounterAny
            | Governed::DrawDuringDrawStepOf(_)
            | Governed::TargetGraveyardCards
            | Governed::TargetWithSpellsOrActivated
            | Governed::CantSearchLibraryByOpponents
            | Governed::SearchLibraries
            | Governed::ControlSearchAndExileFound
            | Governed::AttackingDoesntTap { .. }
            | Governed::BlockSameSector
            | Governed::CycleCards
            | Governed::MayVoteAgain
            | Governed::VotesAgain
            | Governed::ChooseVotes
            | Governed::EchoCostZero
            | Governed::LandDuringCascade
            | Governed::Ignored
            | Governed::EndedFor(_)
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantCauseSacrifice
            | Governed::ProtectTokensFromOwnTriggers
            | Governed::CantBeTargetedByOpponents(_)
            | Governed::CantBeTargetedByOpponentsSpells { .. }
            | Governed::CantBeTargetedByOpponentsAbilities { .. }
            | Governed::CantBeTargetedByAbilities { .. }
            | Governed::CantBeTargetedByOnly(..)
            | Governed::CantBeTargetedBySpells { .. }
            | Governed::TargetedBySource(..)
            | Governed::CantTargetWithAbilities(_)
            | Governed::MustTarget(_)
            | Governed::IgnoreOpponentHexproof
            | Governed::IgnoreOpponentHexproofFor(_)
            | Governed::PreventDamage { .. }
            | Governed::PreventDamageBy { .. }
            | Governed::DamageSourceIsColorless(_)
            | Governed::SpellCosts { .. }
            | Governed::AbilityCosts(_)
            | Governed::AbilityCostsBy { .. }
            | Governed::AbilityCostPart { .. }
            | Governed::UnlockCosts(_)
            | Governed::MorphCost(_)
            | Governed::AlternativeCost { .. }
            | Governed::PayManaValueInstead(_)
            | Governed::GrantWarp { .. }
            | Governed::GrantEvoke { .. }
            | Governed::GrantBlitzAtManaCost(_)
            | Governed::GrantOffspring { .. }
            | Governed::GrantStickerKicker { .. }
            | Governed::CastFreeOnceEachTurn { .. }
            | Governed::LifeForManaValueOnce { .. }
            | Governed::CollectEvidenceInstead { .. }
            | Governed::KeyedCost { .. }
            | Governed::GrantPayment { .. }
            | Governed::GrantCastAbility { .. }
            | Governed::GrantFirstCastAbility { .. }
            | Governed::GrantFirstCastKeyword { .. }
            | Governed::LifeForMana(_)
            | Governed::PayLifeForMana { .. }
            | Governed::LifeForLess { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ForbidLifeAndCreatureSacrifice
            | Governed::ManaAbilitiesCostLife { .. }
            | Governed::GrantEmerge { .. }
            | Governed::GrantMadness(_)
            | Governed::GrantRebound(_)
            | Governed::GrantSplitSecond(_)
            | Governed::GrantConspire(_)
            | Governed::GrantConspireFrom { .. }
            | Governed::GrantCasualty { .. }
            | Governed::PayMoreForCounters { .. }
            | Governed::GrantReplicate(_)
            | Governed::GrantReplicateCost { .. }
            | Governed::Player(_)
            | Governed::PlayerProtection(_)
            | Governed::LoyaltyCosts(_)
            | Governed::ExtraLoyaltyActivations(_)
            | Governed::ExtraPowerUpActivations(_)
            | Governed::ExtraDevotion(_)
            | Governed::MaximumHandSize(_)
            | Governed::ExtraLandPlays(_)
            | Governed::PlayLandsNamed(_)
            | Governed::PlayMatchingLands(_)
            | Governed::PlayLands
            | Governed::PayLifeFromLibrary
            | Governed::PlayLandsFrom(_)
            | Governed::PlayMatchingLandsFrom { .. }
            | Governed::UntapDuringUntapStepOf { .. }
            | Governed::TriggersAgain { .. }
            | Governed::EnteringCausesNoTriggers(_)
            | Governed::DyingCausesNoTriggers(_)
            | Governed::EnteringCausesNoTriggersOf { .. }
            | Governed::OfPermanents { .. }
            | Governed::GetCounters(_)
            | Governed::GetAnyCounters
            | Governed::RemoveCounters { .. }
            | Governed::VentureCap(_)
            | Governed::MoreSpellsThisTurn(_)
            | Governed::CastExiledWithThis { .. }
            | Governed::CastOwnedExiledWithThis { .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::PlayLinkedOneSpellPerTurn
            | Governed::PlayExiledWithThis
            | Governed::LinkedCast(_)
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::CastOneExiledWithThis(_)
            | Governed::PlayOwnedExiledWithThis
            | Governed::CastOncePerType(_)
            | Governed::PlayOwnExiledWithThis
            | Governed::OneForeignCastFromLinkedExile
            | Governed::LinkedPlayOnOwnTurn
            | Governed::PlayOwnExiledThisTurn
            | Governed::LookAtExiledWithThis
            | Governed::CastFromLibraryTop { .. }
            | Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::PlayFromLibraryTopOnceEachTurn { .. }
            | Governed::CastFromLibraryTopWithParts { .. }
            | Governed::CastFromLibraryTopWithHaste(_)
            | Governed::CastTopWithCounter { .. }
            | Governed::GraveyardKeyed { .. }
            | Governed::PlotFromLibraryTop
            | Governed::TapOthersLandsForMana
            | Governed::PlayOtherGraveyardsAsYours
            | Governed::PlayFromHandOf { .. }
            | Governed::PlayOpponentLibraryTop { .. }
            | Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::CastOnceFromGraveyardOf { .. }
            | Governed::CastFromOwnGraveyardExiling(_)
            | Governed::CastTopOfOwnGraveyardExiling(_)
            | Governed::CastFromGraveyardForLife(_)
            | Governed::CastFromAnyGraveyard { .. }
            | Governed::SpendAsAnyColor(_)
            | Governed::SpendAnyTypeToCast(_)
            | Governed::SpendAnyTypeToActivate(_)
            | Governed::SpendColorAsAnyColor(..)
            | Governed::Equip(_)
            | Governed::SpendAsAnyColorToCast(_)
            | Governed::SpendAnyTypeForOneSpell
            | Governed::SpendAsAnyColorForAnything
            | Governed::SpendOnlyAs { .. }
            | Governed::SpendColorAsColor { .. }
            | Governed::PlayFromExile { .. }
            | Governed::CastFromExile { .. }
            | Governed::PlayFromExileOnceEachTurn { .. }
            | Governed::PlayFromYourExile { .. }
            | Governed::LegendRule(_)
            | Governed::RemoveDamageInCleanup(_)
            | Governed::BeSacrificed(_)
            | Governed::Regenerate(_)
            | Governed::PreventOrRedirectDamageTo(_)
            | Governed::CantPhaseIn(_)
            | Governed::CantPhaseOut(_)
            | Governed::CantUntap(_)
            | Governed::BecomeSuspected(_)
            | Governed::Crew(_)
            | Governed::Transform(_)
            | Governed::SpellXAtMost(_)
            | Governed::SpellXIs(_)
            | Governed::CountedAsNamedBySpell { .. }
            | Governed::CantTargetWhenCasting(_)
            | Governed::UmbraArmor(_)
            | Governed::UntapAtMost { .. }
            | Governed::UntapOnlyChosenType(_)
            | Governed::TurnFaceUp(_)
            | Governed::IgnoreHexproof(_)
            | Governed::IgnoreShroud(_)
            | Governed::BecomeEnchanted(_)
            | Governed::GainControl(_)
            | Governed::TriggerWard(_)
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::CantAttackMatchingPlaneswalkers { .. }
            | Governed::PlayerBeAttacked
            | Governed::AttackPlayer(_)
            | Governed::BeAttacked(_)
            | Governed::StationsWith { .. }
            | Governed::StationsWithPowerTimes { .. }
            | Governed::CrewsWith { .. } => unreachable!("a combat rule"),
        }
    }

    /// "Choose two target players. Until your next turn, each creature they control attacks the
    /// other chosen player each combat if able."
    pub(in crate::render) fn attack_each_other(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        if !matches!(rule.what, Governed::AttackEachOther)
            || duration != Duration::UntilYourNextTurn
        {
            return None;
        }
        let who = self.player(rule.players);
        Some(format!(
            "choose {who}. Until your next turn, each creature they control attacks the other \
             chosen player each combat if able"
        ))
    }

    /// "During target opponent's next turn, creatures that player controls attack this
    /// planeswalker if able.", or "... attack you if able."
    pub(in crate::render) fn attack_next_turn(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        if let Governed::MustAttack(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = rule.what
            && filter
                == Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])
            && matches!(rule.players, Players::Target(_))
            && duration == Duration::DuringTheirNextTurn
        {
            let whose = self.possessive(rule.players);
            return Some(format!(
                "during {whose} next turn, each creature that player controls attacks if able"
            ));
        }
        let permanent = match rule.what {
            Governed::PlayersCreaturesAttackPermanentIfAble(permanent) => Some(permanent),
            Governed::PlayersCreaturesAttackYouIfAble => None,
            _ => return None,
        };
        (duration == Duration::DuringTheirNextTurn).then(|| {
            let whose = self.possessive(rule.players);
            let attacked =
                permanent.map_or_else(|| "you".to_owned(), |permanent| self.objects(permanent));
            format!(
                "during {whose} next turn, creatures that player controls attack {attacked} if able"
            )
        })
    }
}

/// "Each player may attack only the nearest opponent in the last chosen direction and planeswalkers
/// controlled by that opponent", with `way` as the words for the direction.
pub(in crate::render) fn nearest_only(who: &str, way: &str) -> String {
    format!(
        "{who} may attack only the nearest opponent {way} and planeswalkers controlled by that \
         opponent"
    )
}
