//! The templates of a change to a rule of the game ([`RuleChange`]) and of a restriction on
//! the mana a mana ability makes ([`ManaRestriction`]).

pub(super) mod again;
mod cast_from;
mod clauses;
mod combat;
mod costs;
mod equip;
mod joined;
mod opposing;
mod parity;
pub(in crate::render) mod requirements;
mod spend;
mod steps;
mod untap;

use super::Ctx;
use super::filters::Kind;
use super::words::{mana_text, number};
use crate::continuous::{AbilitySources, Governed, HandSize, RuleChange, SpellCost, When};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use clauses::{abilities_of, cast_named, zone_list};

impl Ctx {
    /// A change to a rule of the game, such as "each opponent can cast spells only any time
    /// they could cast a sorcery" or "you may cast sorcery spells as though they had flash"
    /// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)).
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub(super) fn rule_change(&mut self, rule: &RuleChange) -> String {
        if let Some(text) = self.parity_restriction(rule) {
            return text;
        }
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
            // "Other players can't play lands or cast spells from their graveyards."
            Governed::PlayFromZone { zones }
                if zones == ZoneSet::GRAVEYARD
                    && (rule.players, rule.when) == (Players::EachOpponent, When::Never) =>
            {
                return "other players can't play lands or cast spells from their graveyards"
                    .to_owned();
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
            // "Loyalty abilities of Jace planeswalkers you control on any player's turn".
            Governed::ActivateLoyaltyAbilities(objects @ Objects::All { .. })
                if rule.when == When::AsInstant =>
            {
                let whose = self.group(objects);
                format!("activate loyalty abilities of {whose} on any player's turn")
            }
            Governed::ActivateLoyaltyAbilities(objects) => {
                let whose = self.whose_loyalty(objects);
                if rule.players == Players::EachPlayer && rule.when == When::Never {
                    return format!("players can't activate {whose} loyalty abilities");
                }
                format!("activate {whose} loyalty abilities")
            }
            // "This creature can't block": of the creatures, not of who declares blocks.
            Governed::Block(objects) => {
                let creatures = self.banned_creatures(objects);
                return clauses::banned(&creatures, "block", rule.when);
            }
            // "Enchanted creature can't attack or block.": of the creatures, as blocking is.
            Governed::AttackOrBlock(objects) => {
                let creatures = self.objects(objects);
                return match rule.when {
                    When::Never => format!("{creatures} can't attack or block"),
                    When::OnlyAsSorcery
                    | When::OnlyOnOwnTurn
                    | When::AsInstant
                    | When::AsUsual
                    | When::Optionally => {
                        format!("{creatures} can attack and block only at a changed time")
                    }
                };
            }
            Governed::AttackYouOrYourPlaneswalkers(attackers) => {
                return self.attack_you_restriction(attackers, &who, rule.when);
            }
            Governed::AttackYou(attackers) => {
                let creatures = self.banned_creatures(attackers);
                // Of the player whom a resolved effect has named: "creatures they control".
                if rule.when == When::Never && rule.players != Players::You {
                    return format!("{creatures} they control can't attack you");
                }
                return clauses::banned(&creatures, &format!("attack {who}"), rule.when);
            }
            Governed::AttackItsOwner(attackers) => {
                return format!("{} can't attack its owner", self.objects(attackers));
            }
            Governed::AttackItsOwnerOrPlaneswalkers(attackers) => {
                return format!(
                    "{} can't attack its owner or planeswalkers its owner controls",
                    self.objects(attackers)
                );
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
            Governed::CantPhaseIn(Objects::All {
                filter: Filter::Any,
                ..
            }) => {
                return "permanents can't phase in".to_owned();
            }
            Governed::CantPhaseIn(objects) => {
                return format!("{} can't phase in", self.objects(objects));
            }
            Governed::CantUntap(objects) => {
                return format!("{} can't become untapped", self.objects(objects));
            }
            Governed::BeSacrificed(objects) => {
                return steps::cant_be_sacrificed(self, objects);
            }
            Governed::Regenerate(objects) => {
                return format!("{} can't be regenerated", self.objects(objects));
            }
            Governed::BecomeSuspected(objects) => {
                return format!("{} can't become suspected", self.objects(objects));
            }
            Governed::Crew(objects) => return self.cant_crew(objects),
            Governed::Transform(objects) => return self.cant_transform(objects),
            // Umbra armor alone is the keyword, which `static_clauses` words with a condition.
            Governed::UmbraArmor(_) => return "umbra armor".to_owned(),
            Governed::UntapOnlyChosenType(types) => return self.untaps_one_type(rule, types),
            // "Players can't untap more than one nonbasic land during their untap steps."
            Governed::UntapAtMost { permanents, limit } => {
                let noun = self.noun(permanents, Kind::Permanent);
                let name = if limit == 1 {
                    noun.singular(Kind::Permanent)
                } else {
                    noun.plural(Kind::Permanent)
                };
                let who = match rule.players {
                    Players::EachPlayer => "players".to_owned(),
                    Players::EachOpponent => "your opponents".to_owned(),
                    _ => who,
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
            // "Ward abilities of creatures your opponents control don't trigger."
            Governed::TriggerWard(objects) => {
                return format!("ward abilities of {} don't trigger", self.group(objects));
            }
            Governed::BeAttacked(objects) => {
                return format!("{} can't be attacked", self.objects(objects));
            }
            Governed::CantAttackMatchingPlaneswalkers { .. } => {
                return self.planeswalkers_protected(rule.what, &who);
            }
            Governed::BeAttackedWithPlaneswalkers => return self.protected_from_attack(&who),
            Governed::PlayerBeAttacked => return format!("creatures can't attack {who}"),
            Governed::SpellXAtMost(max) => return self.x_limit(max),
            Governed::CountedAsNamedBySpell {
                counted_as,
                by_spell,
            } => {
                return format!(
                    "if this card is in a graveyard, effects from spells named {by_spell} count it \
                     as a card named {counted_as}"
                );
            }
            Governed::CantTargetWhenCasting(refused) => return self.cast_target_limit(refused),
            Governed::LegendRule(objects) => {
                let objects = self.group(objects);
                return format!("the \"legend rule\" doesn't apply to {objects}");
            }
            Governed::StationsWith { creatures, by } => return self.stationing(creatures, by),
            Governed::StationsWithPowerTimes { creatures, factor } => {
                return self.stationing_times(creatures, factor);
            }
            Governed::CrewsWith { creatures, by } => return self.crewing(creatures, by),
            Governed::UntapDuringUntapStepOf { .. } | Governed::DrawDuringDrawStepOf(_) => {
                return self.in_others_steps(rule.what);
            }
            Governed::TargetGraveyardCards => return steps::no_graveyard_targets(rule.players),
            Governed::CantTargetWithAbilities(objects) => {
                return steps::untargetable_by_abilities(self, rule.players, objects);
            }
            Governed::CantSearchLibraryByOpponents
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantCauseSacrifice
            | Governed::CantBeTargetedByOpponents(_)
            | Governed::CantBeTargetedByOpponentsSpells { .. }
            | Governed::CantBeTargetedByOpponentsAbilities { .. }
            | Governed::CantBeTargetedBySpells { .. }
            | Governed::TargetedBySource(..)
            | Governed::IgnoreHexproof(_)
            | Governed::IgnoreOpponentHexproof
            | Governed::IgnoreOpponentHexproofFor(_) => {
                return steps::opponent_rule(self, rule.what);
            }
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
            Governed::PlayExiledWithThisForLess(less) => return self.exiled_for_less(&who, less),
            Governed::PlayFromHandOf { opponent } => {
                let whose = self.possessive(opponent);
                return format!("{who} may play lands and cast spells from {whose} hand");
            }
            Governed::PlayOtherGraveyardsAsYours => return self.other_graveyards(rule, false),
            Governed::LookAtExiledWithThis => {
                return format!("{who} may look at cards exiled with {}", self.this);
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => return self.cast_owned_exiled(&who, spells, enters_with),
            Governed::PlayExiledFreeOnceOnYourTurn => return self.exiled_free(&who, rule.players),
            Governed::PlayLinkedOneSpellPerTurn => return self.exiled_one_spell(&who),
            Governed::PlayOwnExiledWithThis => return self.own_exiled(&who, rule.players),
            Governed::PlayOwnExiledThisTurn => {
                return self.own_exiled_this_turn(&who, rule.players);
            }
            Governed::BlockAnyNumber(who) => return self.blocks_more(who, None),
            Governed::BlockAdditional(who, more) => return self.blocks_more(who, Some(more)),
            Governed::BlockAdditionalAmount(who, more) => return self.blocks_counted(who, *more),
            // "This creature can't attack": of the creatures, not of who declares attacks.
            Governed::Attack(attackers) => {
                return self.attack_restriction(rule.players, attackers, rule.when);
            }
            // Of the abilities, not of who would activate them.
            Governed::ActivateAbilities {
                sources: AbilitySources::Named(_),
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
                sources: AbilitySources::InZone(zone),
                mana_abilities: true,
            } if rule.when == When::Never => {
                let zone = crate::render::ability_costs::cards_in(zone);
                return format!("{who} can't activate abilities of {zone}");
            }
            Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: true,
            } if rule.when == When::Never => return format!("{who} can't activate abilities"),
            Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: false,
            } if rule.when == When::Never => {
                return format!("{who} can't activate abilities that aren't mana abilities");
            }
            Governed::ActivateAbilities {
                sources:
                    sources @ (AbilitySources::Others(_)
                    | AbilitySources::AttachedTo
                    | AbilitySources::GraveyardMatching(_)
                    | AbilitySources::InZone(_)
                    | AbilitySources::ChosenPermanent
                    | AbilitySources::Any
                    | AbilitySources::PowerUp),
                mana_abilities,
            } => {
                let sources = self.activated_abilities_of(sources, &who);
                return abilities_of(&sources, rule.when, mana_abilities);
            }
            Governed::CastNamed(named) => {
                return cast_named(named, rule, &who, &self.exiled_namesake());
            }
            Governed::PlayLandsNamed(_) => {
                return "lands with the chosen name can't be played".to_owned();
            }
            // "This spell can't be countered": of the spells, not of who would counter them.
            Governed::Counter(objects) | Governed::CounterBy { objects, .. } => {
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
                        | Players::ClashOpponent
                        | Players::Unable
                        | Players::OpponentsUnable
                        | Players::SacrificedThisWay
                        | Players::LostLifeThisTurn
                        | Players::TargetOrController(_)
                        | Players::DamagedThisWay
                        | Players::Unpaid
                        | Players::WithNumber(_)
                        | Players::DidntDiscard(_)
                        | Players::DidntDiscardCount { .. }
                        | Players::DealtCombatDamageByThisThisTurn
                        | Players::AttackedByThisTurn(_)
                        | Players::OpponentsWhoAttackedYou
                        | Players::OpponentsWho(_)
                        | Players::OpponentsControllingMore(_)
                        | Players::EachOther(_)
                        | Players::Enchanted
                        | Players::DefendingPlayer
                        | Players::GiftRecipient
                        | Players::Chosen
                        | Players::MostLife
                        | Players::LeastLife
                        | Players::Who(..) => format!("{noun} {who} controls"),
                    }
                } else {
                    self.objects(objects)
                };
                let by = if let Governed::CounterBy { by, .. } = rule.what {
                    let noun = self.noun(by, Kind::Spell).plural(Kind::Spell);
                    format!(" by {noun}")
                } else {
                    String::new()
                };
                return match rule.when {
                    When::Never => format!("{spells} can't be countered{by}"),
                    When::OnlyAsSorcery
                    | When::OnlyOnOwnTurn
                    | When::AsInstant
                    | When::AsUsual
                    | When::Optionally => {
                        format!("{spells} can be countered only at a changed time")
                    }
                };
            }
            Governed::CounterAny => return "spells and abilities can't be countered".to_owned(),
            Governed::PreventDamageBy {
                combat_only,
                source,
            } => {
                if rule.when == When::AsUsual {
                    let damage = super::prevention::damage_kind(combat_only.then_some(true));
                    let by = self.damage_sources(source);
                    return format!("prevent all {damage} that would be dealt by {by}");
                }
                return self.unpreventable(combat_only, Some(source));
            }
            Governed::PreventDamage { combat_only } => {
                return self.unpreventable(combat_only, None);
            }
            Governed::TakeStep(_) | Governed::TakePhase(_) => {
                let step = super::words::skipped_noun(rule.what);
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
            // "All morph costs cost {2} more."
            Governed::MorphCost(cost) => {
                if rule.players == Players::EachPlayer {
                    return format!("All morph costs cost {} more", mana_text(cost));
                }
                let pay = if rule.players == Players::You {
                    "pay"
                } else {
                    "pays"
                };
                return format!("Morph costs {who} {pay} cost {} more", mana_text(cost));
            }
            Governed::MaximumHandSize(size) => {
                let whose = self.possessive(rule.players);
                let change = match size {
                    HandSize::Set(n) => number(n),
                    HandSize::Plus(n) => {
                        let verb = if n < 0 { "reduced" } else { "increased" };
                        format!("{verb} by {}", number(n.unsigned_abs()))
                    }
                    HandSize::SetTo(&amount) => format!("equal to {}", self.amount(amount)),
                    HandSize::SevenMinus(&amount) => {
                        format!("equal to seven minus {}", self.amount(amount))
                    }
                };
                return format!("{whose} maximum hand size is {change}");
            }
            Governed::SearchLibraries | Governed::Ignored => return steps::search_ban(rule, &who),
            // "Creatures in each sector can be blocked only by creatures in the same sector."
            Governed::BlockSameSector => return super::sectors::same_sector_blocks(""),
            // "Players can't cycle cards."
            Governed::CycleCards => {
                if rule.players == Players::EachPlayer {
                    return "players can't cycle cards".to_owned();
                }
                "cycle cards".to_owned()
            }
            // "You may pay {0} rather than pay the echo cost for permanents you control."
            Governed::EchoCostZero => {
                return format!(
                    "{who} may pay {{0}} rather than pay the echo cost for permanents {who} control"
                );
            }
            Governed::LandDuringCascade => return super::bring::land_during_cascade(&who),
            // "You can't play lands."
            Governed::PlayLands => {
                if rule.players == Players::EachPlayer {
                    return "players can't play lands".to_owned();
                }
                "play lands".to_owned()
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
            what @ (Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::CastFromLibraryTopWithHaste(_)
            | Governed::CastFromLibraryTopWithParts { .. }) => {
                return self.cast_from_library_top_with_more(rule.players, what);
            }
            Governed::CastTopWithCounter { spells, counter } => {
                let text = self.cast_from_library_top(rule.players, spells, false);
                return format!("{text}{}", super::plays::with_added_counter(counter));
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
            Governed::PayManaValueInstead(spells) => {
                return self.pay_mana_value_instead(spells, &who);
            }
            Governed::KeyedCost {
                spells,
                keyword,
                cost,
            } => return self.keyed_cost(spells, &who, keyword, cost),
            Governed::GraveyardKeyed {
                cards,
                keyword,
                cost,
            } => return self.graveyard_keyed(rule.players, cards, keyword, cost),
            Governed::GrantWarp { cards, cost } => return self.hand_has_warp(cards, cost),
            Governed::GrantEvoke { filter, from, cost } => {
                return self.granted_evoke(filter, from, cost);
            }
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
            | Governed::PayLifeForMana { .. }
            | Governed::LifeForLess { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ForbidLifeAndCreatureSacrifice
            | Governed::ManaAbilitiesCostLife { .. } => return self.life_rule(rule, &who),
            Governed::LoyaltyCosts(_)
            | Governed::ExtraLoyaltyActivations(_)
            | Governed::ExtraPowerUpActivations(_)
            | Governed::ExtraDevotion(_) => {
                return super::paid::numeric_rule(rule.what, &who);
            }
            Governed::GrantEmerge { spells } => return self.granted_emerge(spells, &who),
            Governed::GrantMadness(cards) => return self.granted_madness(cards),
            Governed::GrantRebound(spells) => return self.granted_keyword(spells, "rebound"),
            Governed::GrantSplitSecond(spells) => {
                return self.granted_keyword(spells, "split second");
            }
            Governed::GrantConspire(spells) => return self.granted_conspire(spells),
            Governed::GrantReplicateCost { spells, cost } => {
                return self.granted_replicate(spells, cost);
            }
            Governed::PayMoreForCounters { spells, counter } => {
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                let kind = counter.name();
                return format!(
                    "as an additional cost to cast {spells}, you may pay any amount of mana. \
                     If you do, that permanent enters with that many additional {kind} counters \
                     on it"
                );
            }
            Governed::GrantReplicate(spells) => {
                let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
                return format!(
                    "each {spell} you cast has replicate. The replicate cost is equal to its \
                     mana cost"
                );
            }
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
            Governed::SpendColorAsAnyColor(color, of) => {
                return self.spends_color_to_activate(&who, color, of);
            }
            Governed::Equip(rule) => return equip::says(rule, &who),
            Governed::MustBlock(_)
            | Governed::MustBeBlocked(_)
            | Governed::RequireBlock { .. }
            | Governed::BeBlocked(_)
            | Governed::BlockedBy { .. }
            | Governed::BlocksOnly { .. }
            | Governed::BlocksIfAble { .. }
            | Governed::ReachAgainst(..)
            | Governed::BlocksShadow(_)
            | Governed::BlockThoughTapped(_)
            | Governed::BlockDespiteLandwalk(_)
            | Governed::AttackDespiteDefender(_)
            | Governed::AssignsCombatDamage { .. }
            | Governed::MustAttack(_)
            | Governed::BlocksAnyIfAble(_)
            | Governed::AttacksPlayerIfAble(_)
            | Governed::AttacksPermanentIfAble(..)
            | Governed::PlayersCreaturesAttackPermanentIfAble(_)
            | Governed::AttacksOthersIfAble(_)
            | Governed::MustAttackYouOrPlaneswalkers
            | Governed::AttackLimitAgainst(..)
            | Governed::AllAttackIfAnyDoes
            | Governed::GoadedMatching(_)
            | Governed::Goaded
            | Governed::Alone { .. }
            | Governed::UnlessGreaterPower { .. }
            | Governed::OnlyAttacksAlone(_)
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::AttackCostWithPlaneswalkersBy(_)
            | Governed::AttackTaxPerCounter
            | Governed::AttackHighestLifeOpponent
            | Governed::AttackCostPart { .. }
            | Governed::BlockCost(_)
            | Governed::CombatCostOn(_, _)
            | Governed::CombatCostOnBy(..)
            | Governed::ChooseBlocks(_)
            | Governed::ChooseAttackers(_) => return self.combat_rule(rule.what, &who),
        };
        match (rule.when, rule.what) {
            (When::Never, _) => format!("{who} can't {what}"),
            (When::OnlyAsSorcery, _) => {
                format!("{who} can {what} only any time {they} could cast a sorcery")
            }
            // "Players can cast spells only during their own turns".
            (When::OnlyOnOwnTurn, _) => clauses::only_on_own_turn(rule.players, &who, &what),
            (When::AsInstant, Governed::ActivateLoyaltyAbilities(_)) => {
                format!("{who} may {what} any time {they} could cast an instant")
            }
            (When::AsInstant, _) => clauses::with_flash(&who, &what),
            (When::AsUsual, _) => format!("{who} {what} as usual"),
            (When::Optionally, _) => format!("{who} may choose not to {what}"),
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
