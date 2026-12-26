//! The templates of a change to a rule of the game ([`RuleChange`]) and of a restriction on
//! the mana a mana ability makes ([`ManaRestriction`]).

pub(super) mod again;
mod clauses;
mod costs;
mod equip;
mod joined;
mod requirements;
mod spend;
mod steps;

use super::Ctx;
use super::filters::Kind;
use super::words::{number, plural};
use crate::continuous::{AbilitySources, Governed, HandSize, Named, RuleChange, SpellCost, When};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use clauses::{abilities_of, cast_named, combat_limit, zone_list};

impl Ctx {
    /// A change to a rule of the game, such as "each opponent can cast spells only any time
    /// they could cast a sorcery" or "you may cast sorcery spells as though they had flash"
    /// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)).
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub(super) fn rule_change(&mut self, rule: &RuleChange) -> String {
        let who = self.player(rule.players);
        let they = if rule.players == Players::You {
            "you"
        } else {
            "they"
        };
        let what = match rule.what {
            Governed::VentureCap(limit) => return super::designations::venture_cap(&who, limit),
            Governed::MoreSpellsThisTurn(more) => return clauses::only_more_spells(&who, more),
            Governed::SpellCap { spells, limit } => {
                let noun = self.noun(spells, Kind::Spell);
                let name = if limit == 1 {
                    noun.singular(Kind::Spell)
                } else {
                    noun.plural(Kind::Spell)
                };
                return format!(
                    "{who} can't cast more than {} {name} each turn",
                    number(limit)
                );
            }
            Governed::CastSpells(filter) => {
                if filter.is_mana_value_of_that_spell() {
                    "cast spells with the same mana value as that spell".to_owned()
                } else {
                    let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                    if rule.players == Players::EachPlayer
                        && rule.when == When::Never
                        && filter.has_cast_mana_value_limit()
                    {
                        return format!("{spells} can't be cast");
                    }
                    format!("cast {spells}")
                }
            }
            Governed::CastFromZone { zones, spells } => {
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                let zones = zone_list(zones, "or");
                if rule.players == Players::EachPlayer {
                    return format!("players can't cast {spells} from {zones}");
                }
                format!("cast {spells} from {zones}")
            }
            Governed::PlayFromZone { zones } => {
                let whose = if rule.players == Players::You {
                    "your"
                } else {
                    "their"
                };
                let from = if zones == ZoneSet::HAND {
                    format!("{whose} hand")
                } else {
                    zone_list(zones, "or")
                };
                if rule.players == Players::EachPlayer {
                    return format!("players can't play cards from {from}");
                }
                format!("play cards from {from}")
            }
            Governed::EnterFromZone { objects, from } => {
                let cards = Kind::Card(None);
                let objects = self.noun(objects, cards).plural(cards);
                return format!(
                    "{objects} in {} can't enter the battlefield",
                    zone_list(from, "and")
                );
            }
            Governed::ActivateLoyaltyAbilities(objects) => {
                let whose = self.whose_loyalty(objects);
                format!("activate {whose} loyalty abilities")
            }
            // "This creature can't block": of the creatures, not of who declares blocks.
            Governed::Block(objects) => {
                let creatures = self.banned_creatures(objects);
                return match rule.when {
                    When::Never => format!("{creatures} can't block"),
                    When::OnlyAsSorcery | When::AsInstant | When::AsUsual | When::Optionally => {
                        format!("{creatures} can block only at a changed time")
                    }
                };
            }
            // "Enchanted creature can't attack or block.": of the creatures, as blocking is.
            Governed::AttackOrBlock(objects) => {
                let creatures = self.objects(objects);
                return match rule.when {
                    When::Never => format!("{creatures} can't attack or block"),
                    When::OnlyAsSorcery | When::AsInstant | When::AsUsual | When::Optionally => {
                        format!("{creatures} can attack and block only at a changed time")
                    }
                };
            }
            Governed::AttackYouOrYourPlaneswalkers(attackers) => {
                return self.attack_you_restriction(attackers, &who, rule.when);
            }
            Governed::AttackItsOwner(attackers) => {
                return format!("{} can't attack its owner", self.objects(attackers));
            }
            // "You may choose not to untap this artifact during your untap step."
            Governed::UntapInUntapStep(objects) if rule.when == When::Optionally => {
                return format!(
                    "you may choose not to untap {} during your untap step",
                    self.objects(objects)
                );
            }
            Governed::UntapInUntapStep(objects) => {
                // "Islands don't untap during their controllers' untap steps."
                if rule.what.group().is_some() {
                    let permanents = self.banned_creatures(objects);
                    return format!(
                        "{permanents} don't untap during their controllers' untap steps"
                    );
                }
                // An Aura may be on another player's permanent, "this creature" is always yours.
                let whose = if objects == Objects::AttachedTo {
                    "its controller's"
                } else {
                    "your"
                };
                return format!(
                    "{} doesn't untap during {whose} untap step",
                    self.objects(objects)
                );
            }
            Governed::RemoveDamageInCleanup(objects) => {
                return format!(
                    "damage isn't removed from {} during cleanup steps",
                    self.objects(objects)
                );
            }
            Governed::CantPhaseIn(objects) => {
                return format!("{} can't phase in", self.objects(objects));
            }
            Governed::BeSacrificed(objects) => {
                return format!("{} can't be sacrificed", self.objects(objects));
            }
            Governed::BecomeSuspected(objects) => {
                return format!("{} can't become suspected", self.objects(objects));
            }
            Governed::Crew(objects) => return self.cant_crew(objects),
            // Umbra armor alone is the keyword, which `static_clauses` words with a condition.
            Governed::UmbraArmor(_) => return "umbra armor".to_owned(),
            // "Players can't untap more than one nonbasic land during their untap steps."
            Governed::UntapAtMost { permanents, limit } => {
                let noun = self.noun(permanents, Kind::Permanent);
                let name = if limit == 1 {
                    noun.singular(Kind::Permanent)
                } else {
                    noun.plural(Kind::Permanent)
                };
                let who = if rule.players == Players::EachPlayer {
                    "players".to_owned()
                } else {
                    who
                };
                return format!(
                    "{who} can't untap more than {} {name} during their untap steps",
                    number(limit)
                );
            }
            // "Permanents your opponents control can't be turned face up."
            Governed::TurnFaceUp(objects @ Objects::All { .. }) => {
                return format!("{} can't be turned face up", self.group(objects));
            }
            // The permanent can be turned face up only while it is face down.
            Governed::TurnFaceUp(objects) => {
                return format!(
                    "as long as {} is face down, it can't be turned face up",
                    self.objects(objects)
                );
            }
            // "Creatures your opponents control can be the targets of spells and abilities as
            // though they didn't have hexproof."
            Governed::IgnoreHexproof(objects) => {
                let objects = self.group(objects);
                return format!(
                    "{objects} can be the targets of spells and abilities as though they didn't \
                     have hexproof"
                );
            }
            // "Ward abilities of creatures your opponents control don't trigger."
            Governed::TriggerWard(objects) => {
                let objects = self.group(objects);
                return format!("ward abilities of {objects} don't trigger");
            }
            Governed::BeAttacked(objects) => {
                return format!("{} can't be attacked", self.objects(objects));
            }
            Governed::BeAttackedWithPlaneswalkers => return self.protected_from_attack(&who),
            Governed::SpellXAtMost(max) => return self.x_limit(max),
            Governed::CantTargetWhenCasting(refused) => return self.cast_target_limit(refused),
            Governed::LegendRule(objects) => {
                let objects = self.group(objects);
                return format!("the \"legend rule\" doesn't apply to {objects}");
            }
            Governed::StationsWith { creatures, by } => return self.stationing(creatures, by),
            Governed::CrewsWith { creatures, by } => return self.crewing(creatures, by),
            Governed::UntapDuringUntapStepOf { .. } | Governed::DrawDuringDrawStepOf(_) => {
                return self.in_others_steps(rule.what);
            }
            Governed::TargetGraveyardCards => return steps::no_graveyard_targets(rule.players),
            Governed::CantSearchLibraryByOpponents
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantBeTargetedByOpponents(_)
            | Governed::IgnoreOpponentHexproof => return steps::opponent_rule(self, rule.what),
            Governed::TriggersAgain {
                sources,
                cause,
                spells,
                another,
            } => {
                return self.triggers_again(sources, cause, spells, another);
            }
            Governed::EnteringCausesNoTriggers(f) => return self.silent_event(f, "entering"),
            Governed::DyingCausesNoTriggers(f) => return self.silent_event(f, "dying"),
            Governed::EnteringCausesNoTriggersOf { .. } | Governed::OfPermanents { .. } => {
                return self.permanent_rule(rule.what, &who);
            }
            Governed::GetCounters(kind) => format!("get additional {} counters", kind.name()),
            Governed::GetAnyCounters | Governed::ActivateAbilitiesExceptManaAndLoyalty(_) => {
                return clauses::outright_ban(rule, &who);
            }
            // "You may cast cards exiled with Azula and you may cast them as though they had
            // flash." The mana that may be spent is its own sentence ([`Self::static_clauses`]).
            Governed::CastExiledWithThis { flash, lands, .. } => {
                let as_flash = if flash {
                    format!(" and {who} may cast them as though they had flash")
                } else {
                    String::new()
                };
                let play = if lands { "play" } else { "cast" };
                return format!("{who} may {play} cards exiled with {}{as_flash}", self.this);
            }
            what @ (Governed::PlayExiledWithThis | Governed::PlayOpponentLibraryTop { .. }) => {
                return self.plays_for_any_color(&who, what);
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => return self.cast_owned_exiled(&who, spells, enters_with),
            Governed::PlayExiledFreeOnceOnYourTurn => return self.exiled_free(&who, rule.players),
            Governed::BlockAnyNumber(who) => return self.blocks_more(who, None),
            Governed::BlockAdditional(who, more) => return self.blocks_more(who, Some(more)),
            // "This creature can't attack": of the creatures, not of who declares attacks.
            Governed::Attack(attackers) => return self.attack_restriction(attackers, rule.when),
            // Of the abilities, not of who would activate them.
            Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen | Named::SpellChosen),
                mana_abilities,
            } => {
                let sources = "activated abilities of sources with the chosen name";
                return abilities_of(sources, rule.when, mana_abilities);
            }
            // "Its activated abilities can't be activated", of the permanents an effect named.
            Governed::ActivateAbilitiesOf(objects) => {
                let whose = self.objects_possessive(objects);
                return abilities_of(&format!("{whose} activated abilities"), rule.when, true);
            }
            // "Activated abilities of artifacts can't be activated."
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(filter),
                mana_abilities,
            } => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                // "Your opponents can't ... activate abilities of artifacts, creatures, or
                // enchantments": the ban is on those players, whoever controls the source.
                if rule.players == Players::EachOpponent
                    && rule.when == When::Never
                    && mana_abilities
                {
                    let permanents = permanents.replace(", and ", ", or ");
                    return format!("{who} can't activate abilities of {permanents}");
                }
                let sources = format!("activated abilities of {permanents}");
                return abilities_of(&sources, rule.when, mana_abilities);
            }
            Governed::ActivateAbilities {
                sources:
                    sources @ (AbilitySources::Others(_)
                    | AbilitySources::AttachedTo
                    | AbilitySources::GraveyardMatching(_)
                    | AbilitySources::ChosenPermanent
                    | AbilitySources::Any),
                mana_abilities,
            } => {
                let sources = self.activated_abilities_of(sources, &who);
                return abilities_of(&sources, rule.when, mana_abilities);
            }
            Governed::CastNamed(named) => return cast_named(named, rule, &who),
            // "This spell can't be countered": of the spells, not of who would counter them.
            Governed::Counter(objects) => {
                let spells = if let Objects::All {
                    zone: Zone::Stack,
                    filter,
                } = objects
                {
                    let noun = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                    match rule.players {
                        Players::You => format!("{noun} you control"),
                        Players::EachPlayer => noun,
                        Players::EachOpponent => format!("{noun} your opponents control"),
                        Players::Target(_)
                        | Players::ControllerOf(_)
                        | Players::OwnerOf(_)
                        | Players::ThatPlayer
                        | Players::SubgameNonwinners
                        | Players::Unable
                        | Players::OpponentsUnable
                        | Players::SacrificedThisWay
                        | Players::Unpaid
                        | Players::DealtCombatDamageByThisThisTurn
                        | Players::AttackedByThisTurn(_)
                        | Players::OpponentsWhoAttackedYou
                        | Players::EachOther(_)
                        | Players::Enchanted
                        | Players::DefendingPlayer
                        | Players::GiftRecipient
                        | Players::Chosen
                        | Players::MostLife => format!("{noun} {who} controls"),
                    }
                } else {
                    self.objects(objects)
                };
                return match rule.when {
                    When::Never => format!("{spells} can't be countered"),
                    When::OnlyAsSorcery | When::AsInstant | When::AsUsual | When::Optionally => {
                        format!("{spells} can be countered only at a changed time")
                    }
                };
            }
            Governed::CounterAny => return "spells and abilities can't be countered".to_owned(),
            Governed::PreventDamageBy {
                combat_only,
                source,
            } => {
                return self.unpreventable(combat_only, Some(source));
            }
            Governed::PreventDamage { combat_only } => {
                return self.unpreventable(combat_only, None);
            }
            Governed::TakeStep(step) => {
                let step = super::words::step_noun(step);
                if rule.players == Players::EachPlayer {
                    return format!("players skip their {step}s");
                }
                let whose = self.possessive(rule.players);
                let verb = if rule.players == Players::You {
                    "skip"
                } else {
                    "skips"
                };
                // "Skip your draw step." is an instruction to you, with no subject.
                if rule.players == Players::You {
                    return format!("skip your {step}");
                }
                return format!("{who} {verb} {whose} {step}s");
            }
            Governed::Player(changes) => return self.player_rules(rule.players, changes, false),
            Governed::PlayerProtection(from) => return self.player_protection(from, &who),
            Governed::SpellCosts {
                spells,
                change,
                nth,
            } => {
                return self.spell_cost_change(spells, change, nth, rule.players, &who);
            }
            Governed::AbilityCosts(cost) => return self.ability_cost_change(cost, None, &who),
            Governed::AbilityCostsBy { cost, less } => {
                return self.ability_cost_change(cost, Some(*less), &who);
            }
            // "Unlock costs you pay cost {1} less."
            Governed::UnlockCosts(change) => {
                let pay = if rule.players == Players::You {
                    "pay"
                } else {
                    "pays"
                };
                let change = if let SpellCost::Less(n) = change {
                    format!("{{{n}}} less")
                } else if let SpellCost::More(n) = change {
                    format!("{{{n}}} more")
                } else {
                    unreachable!("the check accepts a fixed change")
                };
                return format!("Unlock costs {who} {pay} cost {change}");
            }
            Governed::MaximumHandSize(size) => {
                let whose = self.possessive(rule.players);
                let change = match size {
                    HandSize::Set(n) => number(n),
                    HandSize::Plus(n) => {
                        let verb = if n < 0 { "reduced" } else { "increased" };
                        format!("{verb} by {}", number(n.unsigned_abs()))
                    }
                    HandSize::SevenMinus(&amount) => {
                        format!("equal to seven minus {}", self.amount(amount))
                    }
                };
                return format!("{whose} maximum hand size is {change}");
            }
            // "You may play an additional land on each of your turns."
            Governed::ExtraLandPlays(n) => {
                let lands = if n == 1 {
                    "an additional land".to_owned()
                } else {
                    format!("{} additional lands", number(n))
                };
                let whose = self.possessive(rule.players);
                return format!("{who} may play {lands} on each of {whose} turns");
            }
            Governed::PayLifeFromLibrary => {
                let whose = self.possessive(rule.players);
                return format!(
                    "if {who} would pay life while {whose} library has at least that many cards \
                     in it, exile that many cards from the top of {whose} library instead"
                );
            }
            Governed::PlayLandsFrom(zone) | Governed::PlayMatchingLandsFrom { zone, .. } => {
                return steps::play_lands_from(self, &who, rule, zone);
            }
            // "You may cast creature spells from the top of your library."
            Governed::CastFromLibraryTop { spells, pay_life } => {
                return self.cast_from_library_top(rule.players, spells, pay_life);
            }
            Governed::CastFromLibraryTopOnceEachTurn { spells } => {
                return self.cast_from_library_top_once_each_turn(rule.players, spells);
            }
            Governed::CastFromLibraryTopWithParts { spells, parts } => {
                return self.cast_from_library_top_with_parts(rule.players, spells, parts);
            }
            Governed::PlotFromLibraryTop => {
                let whose = self.possessive(rule.players);
                return format!(
                    "the top card of {whose} library has plot. The plot cost is equal to its mana \
                     cost. {} may plot nonland cards from the top of {whose} library",
                    super::words::capitalized(&who)
                );
            }
            Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::CastFromOwnGraveyardExiling(_)
            | Governed::CastFromAnyGraveyard { .. } => {
                return self.cast_from_graveyard_rule(rule.players, rule.what);
            }
            Governed::AlternativeCost { .. } => return self.alternative_cost(rule, &who),
            Governed::KeyedCost {
                spells,
                keyword,
                cost,
            } => return self.keyed_cost(spells, &who, keyword, cost),
            Governed::GrantWarp { cards, cost } => return self.hand_has_warp(cards, cost),
            Governed::CastFreeOnceEachTurn { spells, from } => {
                return self.free_once_each_turn(spells, from);
            }
            Governed::CollectEvidenceInstead { spells, evidence } => {
                return self.evidence_instead(rule.players, spells, evidence, &who);
            }
            Governed::GrantPayment { spells, keyword } => {
                return self.granted_payment(spells, rule.players, &who, keyword);
            }
            Governed::LifeForMana(_)
            | Governed::LifeForLess { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ManaAbilitiesCostLife { .. } => return self.life_rule(rule, &who),
            Governed::LoyaltyCosts(_) | Governed::ExtraDevotion(_) => {
                return super::paid::numeric_rule(rule.what, &who);
            }
            Governed::GrantEmerge { spells } => return self.granted_emerge(spells, &who),
            // "You can spend mana of any type to cast creature spells."
            Governed::SpendAnyTypeToCast(filter) => {
                let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                return format!("{who} can spend mana of any type to cast {spells}");
            }
            Governed::SpendAsAnyColorForAnything => {
                return format!("{who} may spend mana as though it were mana of any color");
            }
            // "You may spend mana as though it were mana of any color to cast Case spells."
            Governed::SpendAsAnyColorToCast(filter) => {
                return self.spends_as_any_color(&who, filter);
            }
            // "You may play cards you don't own with stash counters on them from exile, and mana
            // of any type can be spent to cast those spells."
            Governed::PlayFromExile { cards, any_mana } => {
                return self.play_from_exile(&who, cards, any_mana);
            }
            Governed::CastFromExile {
                cards,
                snow_as_any_color,
            } => return self.cast_from_exile(&who, cards, snow_as_any_color),
            Governed::PlayFromExileOnceEachTurn { cards, any_color } => {
                return self.play_from_exile_once_each_turn(&who, cards, any_color);
            }
            Governed::SpendAsAnyColor(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                return format!(
                    "{who} may spend mana as though it were mana of any color to activate abilities of {permanents}"
                );
            }
            Governed::SpendAnyTypeToActivate(of) => return self.spends_any_type_to_activate(of),
            Governed::Equip(rule) => return equip::says(rule, &who),
            Governed::MustBlock(_)
            | Governed::MustBeBlocked(_)
            | Governed::BeBlocked(_)
            | Governed::BlockedBy { .. }
            | Governed::BlocksOnly { .. }
            | Governed::BlocksIfAble { .. }
            | Governed::AttackDespiteDefender(_)
            | Governed::AssignsCombatDamage { .. }
            | Governed::MustAttack(_)
            | Governed::BlocksAnyIfAble(_)
            | Governed::AttacksPlayerIfAble(_)
            | Governed::AttacksOthersIfAble(_)
            | Governed::MustAttackYouOrPlaneswalkers
            | Governed::Goaded
            | Governed::Alone { .. }
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::BlockCost(_) => return self.combat_rule(rule.what, &who),
        };
        match (rule.when, rule.what) {
            (When::Never, _) => format!("{who} can't {what}"),
            (When::OnlyAsSorcery, _) => {
                format!("{who} can {what} only any time {they} could cast a sorcery")
            }
            (When::AsInstant, Governed::ActivateLoyaltyAbilities(_)) => {
                format!("{who} may {what} any time {they} could cast an instant")
            }
            (When::AsInstant, _) => {
                // "Any player may cast Sliver spells as though they had flash".
                let who = if who == "each player" {
                    "any player"
                } else {
                    &who
                };
                format!("{who} may {what} as though they had flash")
            }
            (When::AsUsual, _) => format!("{who} {what} as usual"),
            (When::Optionally, _) => format!("{who} may choose not to {what}"),
        }
    }

    /// A combat requirement, restriction or cost to attack, said of the creatures it is about
    /// or, of a cost to attack, of the players `who` it protects: "All creatures able to block
    /// this creature do so.", "No more than one creature can attack each combat."
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per rule.
    fn combat_rule(&mut self, what: Governed, who: &str) -> String {
        match what {
            Governed::MustBlock(objects) => {
                let attackers = self.objects(objects);
                format!("all creatures able to block {attackers} do so")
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
            Governed::AttackDespiteDefender(objects) => self.attack_despite_defender(objects, ""),
            Governed::MustAttack(objects) => self.attacks_if_able(objects, "each combat"),
            Governed::BlocksAnyIfAble(objects) => self.blocks_any_if_able(objects, "each combat"),
            what @ Governed::BlocksIfAble { .. } => self.blocks_if_able(what),
            Governed::AttacksPlayerIfAble(objects) => self.attacks_players(objects, who),
            Governed::AttacksOthersIfAble(objects) => self.attacks_others(objects, who),
            Governed::MustAttackYouOrPlaneswalkers => requirements::must_attack_you(who),
            // Only "goad [objects]" starts it, which says it so ([`Self::goad`]).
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
            Governed::CombatLimit {
                attackers,
                blockers,
            } => combat_limit(attackers, blockers),
            // Of the attackers, not of the players they would attack.
            Governed::AttackCost(cost) => {
                format!(
                    "creatures can't attack {who} unless their controller pays {} for each \
                     creature they control that's attacking {who}",
                    super::words::mana_text(cost)
                )
            }
            Governed::AttackCostWithPlaneswalkers(cost) => format!(
                "creatures can't attack {who} or planeswalkers {who} control unless their \
                 controller pays {} for each of those creatures",
                super::words::mana_text(cost)
            ),
            // Of every player's creatures, so it names no player.
            Governed::BlockCost(cost) => format!(
                "creatures can't block unless their controller pays {} for each of those creatures",
                super::words::mana_text(cost)
            ),
            Governed::SpellCap { .. }
            | Governed::CastSpells(_)
            | Governed::CastNamed(_)
            | Governed::CastFromZone { .. }
            | Governed::PlayFromZone { .. }
            | Governed::EnterFromZone { .. }
            | Governed::TakeStep(_)
            | Governed::ActivateLoyaltyAbilities(_)
            | Governed::Block(_)
            | Governed::UntapInUntapStep(_)
            | Governed::BlockAnyNumber(_)
            | Governed::BlockAdditional(..)
            | Governed::Attack(_)
            | Governed::AttackOrBlock(_)
            | Governed::AttackYouOrYourPlaneswalkers(_)
            | Governed::AttackItsOwner(_)
            | Governed::ActivateAbilities { .. }
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            | Governed::ActivateAbilitiesOf(_)
            | Governed::Counter(_)
            | Governed::CounterAny
            | Governed::DrawDuringDrawStepOf(_)
            | Governed::TargetGraveyardCards
            | Governed::CantSearchLibraryByOpponents
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantBeTargetedByOpponents(_)
            | Governed::IgnoreOpponentHexproof
            | Governed::PreventDamage { .. }
            | Governed::PreventDamageBy { .. }
            | Governed::SpellCosts { .. }
            | Governed::AbilityCosts(_)
            | Governed::AbilityCostsBy { .. }
            | Governed::UnlockCosts(_)
            | Governed::AlternativeCost { .. }
            | Governed::GrantWarp { .. }
            | Governed::CastFreeOnceEachTurn { .. }
            | Governed::CollectEvidenceInstead { .. }
            | Governed::KeyedCost { .. }
            | Governed::GrantPayment { .. }
            | Governed::LifeForMana(_)
            | Governed::LifeForLess { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ManaAbilitiesCostLife { .. }
            | Governed::GrantEmerge { .. }
            | Governed::Player(_)
            | Governed::PlayerProtection(_)
            | Governed::LoyaltyCosts(_)
            | Governed::ExtraDevotion(_)
            | Governed::MaximumHandSize(_)
            | Governed::ExtraLandPlays(_)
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
            | Governed::VentureCap(_)
            | Governed::MoreSpellsThisTurn(_)
            | Governed::CastExiledWithThis { .. }
            | Governed::CastOwnedExiledWithThis { .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::PlayExiledWithThis
            | Governed::CastFromLibraryTop { .. }
            | Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::CastFromLibraryTopWithParts { .. }
            | Governed::PlotFromLibraryTop
            | Governed::PlayOpponentLibraryTop { .. }
            | Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::CastFromOwnGraveyardExiling(_)
            | Governed::CastFromAnyGraveyard { .. }
            | Governed::SpendAsAnyColor(_)
            | Governed::SpendAnyTypeToCast(_)
            | Governed::SpendAnyTypeToActivate(_)
            | Governed::Equip(_)
            | Governed::SpendAsAnyColorToCast(_)
            | Governed::SpendAsAnyColorForAnything
            | Governed::PlayFromExile { .. }
            | Governed::CastFromExile { .. }
            | Governed::PlayFromExileOnceEachTurn { .. }
            | Governed::LegendRule(_)
            | Governed::RemoveDamageInCleanup(_)
            | Governed::BeSacrificed(_)
            | Governed::CantPhaseIn(_)
            | Governed::BecomeSuspected(_)
            | Governed::Crew(_)
            | Governed::SpellXAtMost(_)
            | Governed::CantTargetWhenCasting(_)
            | Governed::UmbraArmor(_)
            | Governed::UntapAtMost { .. }
            | Governed::TurnFaceUp(_)
            | Governed::IgnoreHexproof(_)
            | Governed::TriggerWard(_)
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::BeAttacked(_)
            | Governed::StationsWith { .. }
            | Governed::CrewsWith { .. } => unreachable!("a combat rule"),
        }
    }

    /// A group of permanents without its "all": "creatures your opponents control".
    fn group(&mut self, objects: Objects) -> String {
        let objects = self.objects(objects);
        (objects.strip_prefix("all ").map(str::to_owned)).unwrap_or(objects)
    }

    /// "[Creature] can attack[when] as though it didn't have defender": `when` is `""` of a
    /// static ability ("Each creature you control can attack as though it didn't have
    /// defender.") and `" this turn"` of a one-shot rule change ("This creature can attack
    /// this turn as though it didn't have defender.").
    pub(super) fn attack_despite_defender(&mut self, objects: Objects, when: &str) -> String {
        let (subject, pronoun) = if let Objects::All { zone, filter } = objects {
            let kind = super::filters::Kind::of_zone(zone);
            // "Modified creatures you control can attack as though they didn't have
            // defender": a creature quality in front of the noun is worded as a plural
            // group, while "each creature you control" has none.
            if matches!(filter, Filter::All(parts) if parts.contains(&Filter::Modified)) {
                (self.noun(filter, kind).plural(kind), "they")
            } else {
                (
                    format!("each {}", self.noun(filter, kind).singular(kind)),
                    "it",
                )
            }
        } else {
            let pronoun = if self.is_plural(objects) {
                "they"
            } else {
                "it"
            };
            (self.objects(objects), pronoun)
        };
        format!("{subject} can attack{when} as though {pronoun} didn't have defender")
    }

    /// Renders a skipped untap ([`Effect::SkipNextUntap`](crate::Effect::SkipNextUntap)):
    /// "target creature doesn't untap during its controller's next untap step", or, of
    /// targets named before, "it doesn't untap" or "those creatures don't untap during their
    /// controller's next untap step".
    pub(super) fn skip_next_untap(&mut self, objects: Objects) -> String {
        let plural = self.is_plural(objects);
        let (verb, their) = if plural {
            ("don't", "their")
        } else {
            ("doesn't", "its")
        };
        let subject = if let Objects::Target(n) = objects
            && self.mentioned.get(n.index()) == Some(&true)
        {
            let filter = self.targets[n.index()].filter;
            let that = self.noun(filter, Kind::Permanent).that_permanent();
            if plural {
                format!("those {}s", that.trim_start_matches("that "))
            } else {
                // "Tap target permanent. It doesn't untap during its controller's next untap
                // step": Oracle also says "That creature" for some cards, which a card
                // that prints it pins as a wording difference.
                if opposing(filter) {
                    "that creature".to_owned()
                } else {
                    "it".to_owned()
                }
            }
        } else {
            self.objects(objects)
        };
        // A permanent's own cost or ability is its controller's to use, so of itself it says
        // "your".
        let whose = if objects == Objects::This && self.trigger.is_none() {
            "your".to_owned()
        } else {
            format!("{their} controller's")
        };
        format!("{subject} {verb} untap during {whose} next untap step")
    }

    /// Renders goading ([`Effect::Goad`](crate::Effect::Goad)): "goad target creature".
    pub(super) fn goad(&mut self, objects: Objects) -> String {
        format!("goad {}", self.objects(objects))
    }

    /// Renders a change to a permanent's prepared designation.
    pub(super) fn set_prepared(&mut self, objects: Objects, prepared: bool) -> String {
        let verb = ["becomes", "become"][usize::from(self.is_plural(objects))];
        let designation = if prepared { "prepared" } else { "unprepared" };
        format!("{} {verb} {designation}", self.objects(objects))
    }
}

/// Whether the filter asks for what an opponent controls, which Oracle then calls "that
/// creature": "Tap target creature an opponent controls. That creature doesn't untap ...".
fn opposing(filter: Filter) -> bool {
    match filter {
        Filter::All(fs) => fs.iter().any(|&f| opposing(f)),
        _ => filter == Filter::Whose(&Players::EachOpponent),
    }
}
