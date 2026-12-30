//! The templates of a change to a rule of the game ([`RuleChange`]) and of a restriction on
//! the mana a mana ability makes ([`ManaRestriction`]).

pub(super) mod again;
mod bans;
mod cast_from;
mod clauses;
pub(in crate::render) mod combat;
pub(in crate::render) mod costs;
mod equip;
mod joined;
mod life_once;
mod limits;
use limits::{morph_cost, unlock_costs};
mod objects;
mod opposing;
mod parity;
pub(in crate::render) mod requirements;
mod spend;
pub(in crate::render) mod steps;
mod untap;

use super::Ctx;
use super::filters::Kind;
use super::words::capitalized;
use crate::Types;
use crate::continuous::{FirstKeyword, Governed, RuleChange, When};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use clauses::{abilities_of, cast_named, play_lands_named, zone_list};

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
            Governed::SpellCap { spells, limit } => return self.spell_cap(&who, spells, limit),
            Governed::CastSpells(Filter::AnyOf([first, second]))
                if rule.when == When::AsInstant
                    && matches!(first, Filter::SubtypeWord(_))
                    && matches!(second, Filter::Types(_)) =>
            {
                let first = self.noun(*first, Kind::Spell).plural(Kind::Spell);
                let second = self.noun(*second, Kind::Spell).plural(Kind::Spell);
                format!("cast {first} and {second}")
            }
            Governed::CastSpells(filter) => {
                if filter.is_mana_value_of_that_spell() {
                    "cast spells with the same mana value as that spell".to_owned()
                } else {
                    let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                    // "Players can't cast spells during combat."
                    if rule.players == Players::EachPlayer
                        && rule.when == When::Never
                        && filter == Filter::Any
                    {
                        return format!("players can't cast {spells}");
                    }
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
            Governed::AttackYouOrYourPlaneswalkers(attackers)
            | Governed::AttackYouOrYourPermanents(attackers) => {
                let theirs = if let Governed::AttackYouOrYourPermanents(_) = rule.what {
                    "permanents"
                } else {
                    "planeswalkers"
                };
                if rule.when == When::Never
                    && rule.players != Players::You
                    && matches!(
                        attackers,
                        Objects::All {
                            zone: crate::Zone::Battlefield,
                            filter: Filter::Any,
                        }
                    )
                {
                    let player = self.player(rule.players);
                    return format!("{player} can't attack you or {theirs} you control");
                }
                return self.attack_you_restriction(attackers, (&who, theirs), rule.when);
            }
            Governed::AttackPlayersOrPlaneswalkers(attackers, attacked) => {
                return self.cant_attack_players(attackers, attacked);
            }
            Governed::AttackYou(attackers) => {
                if rule.players == Players::You
                    && let Some(text) = only_attackers(attackers)
                {
                    return text;
                }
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
            Governed::CannotRepeatDefender => {
                return format!(
                    "{} can't attack a player it has already attacked this turn",
                    self.objects(Objects::This)
                );
            }
            // "You may choose not to untap this artifact during your untap step."
            Governed::UntapInUntapStep(objects) if rule.when == When::Optionally => {
                return format!(
                    "you may choose not to untap {} during your untap step",
                    self.objects(objects)
                );
            }
            Governed::UntapInUntapStep(objects) => return self.stays_tapped(rule.what, objects),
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
            Governed::RemoveCounters { on, kind } => {
                return format!(
                    "{} counters can't be removed from {}",
                    kind.name(),
                    self.objects(on)
                );
            }
            Governed::BeSacrificed(objects) => {
                return steps::cant_be_sacrificed(self, objects);
            }
            what if what.is_about_what_the_target_damages() => {
                return "if the creature deals damage to a creature this turn, the creature dealt \
                        damage can't be regenerated"
                    .to_owned();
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
            Governed::UntapAtMost { permanents, limit } => {
                return self.untap_at_most(rule.players, who, permanents, limit);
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
            Governed::AttackPlayer(attacked) => {
                return format!("{who} can't attack {}", self.player(attacked));
            }
            Governed::SpellXAtMost(max) => return self.x_limit(max),
            Governed::SpellXIs(amount) => {
                // "The number of artifact and/or creature cards": a card of both types counts once.
                let counted = self.amount(*amount).replacen(" and ", " and/or ", 1);
                return format!("X is {counted} as you cast this spell");
            }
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
            Governed::TargetWithSpellsOrActivated => {
                return steps::untargetable_but_by_triggers(rule.players, &who);
            }
            Governed::CantTargetWithAbilities(objects) => {
                return steps::untargetable_by_abilities(self, rule.players, objects);
            }
            Governed::MustTarget(objects) => {
                return steps::must_target(self, rule.players, objects);
            }
            Governed::CantSearchLibraryByOpponents
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantCauseSacrifice
            | Governed::ProtectTokensFromOwnTriggers
            | Governed::CantBeTargetedByOpponents(_)
            | Governed::CantBeTargetedByOpponentsSpells { .. }
            | Governed::CantBeTargetedByOpponentsAbilities { .. }
            | Governed::CantBeTargetedByOnly(..)
            | Governed::CantBeTargetedBySpells { .. }
            | Governed::TargetedBySource(..)
            | Governed::IgnoreHexproof(_)
            | Governed::IgnoreShroud(_)
            | Governed::BecomeEnchanted(_)
            | Governed::GainControl(_)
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
            Governed::PlayOneExiledWithThis => {
                return format!("{who} may play a card exiled with {}", self.this);
            }
            Governed::PlayOwnedExiledWithThis => {
                return format!("{who} may play cards {who} own exiled with {}", self.this);
            }
            Governed::CastOncePerType(objects) => {
                let cards = self.objects(objects);
                return format!(
                    "for each nonland card type, {who} may cast a spell of that type from among \
                     {cards} without paying its mana cost"
                );
            }
            Governed::PlayFromHandOf { opponent } => {
                let whose = self.possessive(opponent);
                return format!("{who} may play lands and cast spells from {whose} hand");
            }
            Governed::PlayOtherGraveyardsAsYours => return self.other_graveyards(rule, false),
            // Piracy's "you may tap lands you don't control for mana. Spend this mana only to
            // cast spells."
            Governed::TapOthersLandsForMana => {
                let they = if rule.players == Players::You {
                    "you"
                } else {
                    "they"
                };
                return format!(
                    "{who} may tap lands {they} don't control for mana. Spend this mana only to \
                     cast spells"
                );
            }
            Governed::LookAtExiledWithThis => {
                return format!("{who} may look at cards exiled with {}", self.this);
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => return self.cast_owned_exiled(&who, spells, enters_with),
            Governed::PlayExiledFreeOnceOnYourTurn => return self.exiled_free(&who, rule.players),
            Governed::LinkedCast(linked) => return self.linked_cast(&who, linked),
            Governed::PlayLinkedOneSpellPerTurn => return self.exiled_one_spell(&who),
            Governed::OneForeignCastFromLinkedExile => {
                return super::plays::one_foreign_exiled(&self.this);
            }
            Governed::LinkedPlayOnOwnTurn => {
                return super::plays::one_linked_play(&self.this);
            }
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
            Governed::ActivateAbilities {
                sources,
                mana_abilities,
            } => return self.activation_ban(rule, sources, mana_abilities, &who),
            // "Enchanted creature's activated abilities with {T} in their costs can't be activated."
            Governed::ActivateTapAbilities(sources) => {
                let sources = self.activated_abilities_of(sources, &who);
                let sources = format!("{sources} with {{T}} in their costs");
                return abilities_of(&sources, rule.when, true);
            }
            // "Its activated abilities can't be activated", of the permanents an effect named.
            Governed::ActivateAbilitiesOf(objects) => {
                let whose = self.objects_possessive(objects);
                return abilities_of(&format!("{whose} activated abilities"), rule.when, true);
            }
            // "Spells with the chosen names can't be cast", of the names two players chose.
            Governed::CastNamed(named @ crate::Named::Chosen)
                if self.chosen_name_or_names(named) == "names" && rule.when == When::Never =>
            {
                return "spells with the chosen names can't be cast".to_owned();
            }
            Governed::CastNamed(named) => {
                let exiled = match named.permanents() {
                    Some(&permanents) => self.a_permanent(permanents),
                    None => self.exiled_namesake(),
                };
                return cast_named(named, rule, &who, &exiled);
            }
            Governed::PlayLandsNamed(named) if let Some(&permanents) = named.permanents() => {
                let nonbasic = matches!(named, crate::Named::NonbasicOfPermanent(_));
                let lands = if nonbasic { "nonbasic lands" } else { "lands" };
                return play_lands_named(&who, lands, &self.a_permanent(permanents));
            }
            Governed::PlayLandsNamed(named) => {
                let name = self.chosen_name_or_names(named);
                return format!("lands with the chosen {name} can't be played");
            }
            // "This spell can't be countered": of the spells, not of who would counter them.
            Governed::Counter(objects) | Governed::CounterBy { objects, .. } => {
                return self.uncounterable(rule, objects, &who);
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
            Governed::TakeStep(_) | Governed::TakePhase(_) => return self.skipped(rule, &who),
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
            Governed::AbilityCostPart { cost, part } => {
                let abilities = self.activated_abilities_of(cost.sources, &who);
                let part = capitalized(&self.cost_part(*part).unwrap_or_default());
                return if let Some(color) = cost.per_symbol() {
                    let color = crate::naming::mana_color(color);
                    format!(
                        "activated abilities cost an additional \"{part}\" to activate for each {color} mana symbol in their activation costs"
                    )
                } else {
                    format!("{abilities} cost an additional \"{part}\" to activate")
                };
            }
            Governed::UnlockCosts(change) => return unlock_costs(rule.players, &who, change),
            Governed::MorphCost(cost) => return morph_cost(rule.players, &who, cost),
            Governed::MaximumHandSize(size) => return self.hand_size(rule.players, size),
            Governed::SearchLibraries
            | Governed::ControlSearchAndExileFound
            | Governed::Ignored
            | Governed::EndedFor(_) => return steps::search_ban(rule, &who),
            // "Creatures in each sector can be blocked only by creatures in the same sector."
            Governed::BlockSameSector => return super::sectors::same_sector_blocks(""),
            // "Attacking doesn't cause creatures you control to tap", and `again` adds the rest.
            Governed::AttackingDoesntTap { creatures, .. } => {
                return format!("attacking doesn't cause {} to tap", self.group(creatures));
            }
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
            // "While voting, you may vote an additional time."
            Governed::MayVoteAgain => {
                return format!("while voting, {who} may vote an additional time");
            }
            // "While voting, you get an additional vote."
            Governed::VotesAgain => {
                return format!("while voting, {who} get an additional vote");
            }
            // "You choose how each player votes this turn.", whose duration the effect adds.
            Governed::ChooseVotes => return format!("{who} choose how each player votes"),
            Governed::LandDuringCascade => return super::bring::land_during_cascade(&who),
            // "You can't play lands."
            Governed::PlayLands => {
                if rule.players == Players::EachPlayer {
                    return "players can't play lands".to_owned();
                }
                "play lands".to_owned()
            }
            Governed::ExtraLandPlays(n) => return self.extra_lands(rule.players, &who, n),
            Governed::PayLifeFromLibrary => return self.life_from_library(rule.players, &who),
            Governed::PlayLandsFrom(zone) | Governed::PlayMatchingLandsFrom { zone, .. } => {
                return steps::play_lands_from(self, &who, rule, zone);
            }
            // "You may cast creature spells from the top of your library."
            Governed::CastFromLibraryTop { spells, pay_life } => {
                let text = self.cast_from_library_top(rule.players, spells, pay_life);
                return if rule.when == When::AsInstant {
                    format!(
                        "{text}. If {who} cast a spell this way, {who} may cast it as though it had flash"
                    )
                } else {
                    text
                };
            }
            what @ (Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::PlayFromLibraryTopOnceEachTurn { .. }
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
            | Governed::CastTopOfOwnGraveyardExiling(_)
            | Governed::CastFromGraveyardForLife(_)
            | Governed::CastFromAnyGraveyard { .. } => {
                return self.cast_from_graveyard_rule(rule.players, rule.what);
            }
            Governed::CastOnceFromGraveyardOf { player, filter } => {
                return self.cast_once_from_graveyard_of(rule.players, player, filter);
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
            Governed::GrantOffspring { spells, cost } => {
                return self.granted_offspring(spells, cost);
            }
            Governed::GrantBlitzAtManaCost(spells) => return self.granted_blitz(spells),
            Governed::CastFreeOnceEachTurn { spells, from } => {
                return self.free_once_each_turn(spells, from);
            }
            Governed::LifeForManaValueOnce { spells, from } => {
                return self.life_for_mana_value_once(spells, from);
            }
            Governed::CollectEvidenceInstead { spells, evidence } => {
                return self.evidence_instead(rule.players, spells, evidence, &who);
            }
            Governed::GrantPayment { spells, keyword } => {
                return self.granted_payment(spells, rule.players, &who, keyword);
            }
            Governed::GrantCastAbility { spells, grant } => {
                return self.granted_cast_ability(spells, rule.players, &who, grant);
            }
            Governed::GrantFirstCastAbility { spells, grant } => {
                let keyword = self.cast_ability_keyword(grant);
                return self.first_spell_has(spells, rule.players, &who, keyword);
            }
            Governed::GrantFirstCastKeyword { spells, keyword } => {
                let keyword = match keyword {
                    FirstKeyword::Payment(keyword) => {
                        crate::continuous::payment_keyword(keyword).to_owned()
                    }
                    FirstKeyword::Casualty(minimum) => format!("casualty {minimum}"),
                    FirstKeyword::Assist => "assist".to_owned(),
                };
                return self.first_spell_has(spells, rule.players, &who, &keyword);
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
            Governed::GrantConspire(spells) => return self.granted_conspire(spells, None),
            Governed::GrantConspireFrom { spells, from } => {
                return self.granted_conspire(spells, Some(from));
            }
            Governed::GrantCasualty { spells, minimum } => {
                return self.granted_casualty(spells, minimum);
            }
            Governed::GrantReplicateCost { spells, cost } => {
                return self.granted_replicate(spells, cost);
            }
            Governed::PayMoreForCounters { spells, counter } => {
                return self.pays_more_for_counters(spells, counter);
            }
            Governed::GrantReplicate(spells) => return self.granted_replicate_at_mana_cost(spells),
            // "You can spend mana of any type to cast creature spells."
            Governed::SpendAnyTypeToCast(filter) => {
                let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                return format!("{who} can spend mana of any type to cast {spells}");
            }
            Governed::SpendAsAnyColorForAnything => {
                return format!("{who} may spend mana as though it were mana of any color");
            }
            Governed::SpendOnlyAs { color } => {
                let color = crate::render::words::mana_color(color);
                return format!(
                    "{who} may spend {color} mana as though it were mana of any color. {who} may \
                     spend other mana only as though it were colorless mana"
                );
            }
            Governed::SpendColorAsColor { from, to } => {
                let [from, to] = [from, to].map(crate::render::words::mana_color);
                return format!("{who} may spend {from} mana as though it were {to} mana");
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
            Governed::PlayFromYourExile { cards, spells } => {
                return self.play_from_your_exile(&who, cards, spells);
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
            | Governed::MustBlockBy { .. }
            | Governed::BeBlocked(_)
            | Governed::BlockedBy { .. }
            | Governed::BlocksOnly { .. }
            | Governed::BlocksIfAble { .. }
            | Governed::ReachAgainst(..)
            | Governed::BlocksShadow(_)
            | Governed::BlocksAsThoughShadow(_)
            | Governed::BlockThoughTapped(_)
            | Governed::BlockDespiteLandwalk(_)
            | Governed::AttackDespiteDefender(_)
            | Governed::AttackAsThoughHasty { .. }
            | Governed::AttackDespiteDefenderAgainst(_)
            | Governed::AssignsCombatDamage { .. }
            | Governed::MustAttack(_)
            | Governed::BlocksAnyIfAble(_)
            | Governed::AttacksPlayerIfAble(_)
            | Governed::AttacksPermanentIfAble(..)
            | Governed::PlayersCreaturesAttackPermanentIfAble(_)
            | Governed::PlayersCreaturesAttackYouIfAble
            | Governed::AttackEachOther
            | Governed::BlocksByRandomPiles
            | Governed::AttacksOthersIfAble(_)
            | Governed::MustAttackYouOrPlaneswalkers
            | Governed::AtLeastOneAttacker
            | Governed::AttackLimitAgainst(..)
            | Governed::AllAttackIfAnyDoes
            | Governed::AllAttackIfAnyMatchingDoes(_)
            | Governed::AllAttackIfThisDoes
            | Governed::AttacksIfOthersAttack(_)
            | Governed::GoadedMatching(_)
            | Governed::Goaded
            | Governed::Alone { .. }
            | Governed::UnlessGreaterPower { .. }
            | Governed::UnlessOthers { .. }
            | Governed::UnlessAlso { .. }
            | Governed::OnlyTheseAttack(_)
            | Governed::OnlyTheseBlock(_)
            | Governed::OnlyAttacksAlone(_)
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::AttackCostBy(_)
            | Governed::AttackCostWithPlaneswalkersBy(_)
            | Governed::AttackCostAnywhereBy(_)
            | Governed::AttackTaxPerCounter
            | Governed::WalkerAttackTax(_)
            | Governed::AttackLifeCost { .. }
            | Governed::AttackNearest(_)
            | Governed::AttackHighestLifeOpponent
            | Governed::AttackCostPart { .. }
            | Governed::AttackOrBlockCostPart(_)
            | Governed::BlockCost(_)
            | Governed::BlockCostAgainst { .. }
            | Governed::BlockCostBy(_)
            | Governed::CombatCostOn(_, _)
            | Governed::AttackCostOn(_, _)
            | Governed::CombatCostOnBy(..)
            | Governed::ChooseBlocks(_)
            | Governed::AttackerChoosesBlocks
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
}

/// "You can't be attacked except by creatures with flying and/or islandwalk": every creature
/// with none of two or more keywords, said the other way round.
fn only_attackers(attackers: Objects) -> Option<String> {
    let Objects::All {
        filter: Filter::All([Filter::Types(Types::CREATURE), rest @ ..]),
        ..
    } = attackers
    else {
        return None;
    };
    let mut keywords = Vec::new();
    for part in rest {
        let &Filter::Not(&Filter::Keywords(keyword)) = part else {
            return None;
        };
        keywords.extend(super::words::keywords(keyword));
    }
    (keywords.len() > 1).then(|| {
        format!(
            "you can't be attacked except by creatures with {}",
            keywords.join(" and/or ")
        )
    })
}
