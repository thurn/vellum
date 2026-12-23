//! The templates of a change to a rule of the game ([`RuleChange`]) and of a restriction on
//! the mana a mana ability makes ([`ManaRestriction`]).

mod clauses;
mod spend;

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::continuous::{AbilitySources, Governed, HandSize, Named, RuleChange, SpellCost, When};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use clauses::{abilities_of, combat_limit, zone_list};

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
                let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                if rule.players == Players::EachPlayer
                    && rule.when == When::Never
                    && filter.has_cast_mana_value_limit()
                {
                    return format!("{spells} can't be cast");
                }
                format!("cast {spells}")
            }
            Governed::CastFromZone { zones, spells } => {
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                let zones = zone_list(zones, "or");
                if rule.players == Players::EachPlayer {
                    return format!("players can't cast {spells} from {zones}");
                }
                format!("cast {spells} from {zones}")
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
                let whose = self.objects_possessive(objects);
                format!("activate {whose} loyalty abilities")
            }
            // "This creature can't block": of the creatures, not of who declares blocks.
            Governed::Block(objects) => {
                let creatures = self.objects(objects);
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
            // "You may choose not to untap this artifact during your untap step."
            Governed::UntapInUntapStep(objects) if rule.when == When::Optionally => {
                return format!(
                    "you may choose not to untap {} during your untap step",
                    self.objects(objects)
                );
            }
            Governed::UntapInUntapStep(objects) => {
                return format!(
                    "{} doesn't untap during your untap step",
                    self.objects(objects)
                );
            }
            Governed::LegendRule(objects) => {
                let objects = self.objects(objects);
                let objects = objects.strip_prefix("all ").unwrap_or(&objects);
                return format!("the \"legend rule\" doesn't apply to {objects}");
            }
            Governed::BlockAnyNumber(objects) => {
                return format!(
                    "{} can block any number of creatures",
                    self.objects(objects)
                );
            }
            // "This creature can't attack unless defending player controls an Island": of the
            // creatures, not of who declares attacks.
            Governed::Attack {
                attackers,
                unless_defender_controls,
            } => return self.attack_restriction(attackers, unless_defender_controls, rule.when),
            // Of the abilities, not of who would activate them.
            Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities,
            } => {
                let sources = "activated abilities of sources with the chosen name";
                return abilities_of(sources, rule.when, mana_abilities);
            }
            // "Activated abilities of artifacts can't be activated."
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(filter),
                mana_abilities,
            } => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                let sources = format!("activated abilities of {permanents}");
                return abilities_of(&sources, rule.when, mana_abilities);
            }
            Governed::ActivateAbilities {
                sources: sources @ (AbilitySources::AttachedTo | AbilitySources::Any),
                mana_abilities,
            } => {
                let sources = self.activated_abilities_of(sources, &who);
                return abilities_of(&sources, rule.when, mana_abilities);
            }
            // "Spells with the chosen name can't be cast": of the spells, not of who would
            // cast them.
            Governed::CastNamed(Named::Chosen) => {
                let spells = "spells with the chosen name";
                return match rule.when {
                    When::Never => format!("{spells} can't be cast"),
                    When::OnlyAsSorcery | When::AsInstant | When::AsUsual | When::Optionally => {
                        format!("{spells} can be cast only at a changed time")
                    }
                };
            }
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
            Governed::PreventDamage => return "damage can't be prevented".to_owned(),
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
                return format!("{who} {verb} {whose} {step}s");
            }
            Governed::Player(changes) => return self.player_rules(rule.players, changes, false),
            Governed::SpellCosts { spells, change } => {
                return self.spell_cost_change(spells, change, rule.players, &who);
            }
            Governed::AbilityCosts(cost) => return self.ability_cost_change(cost, &who),
            Governed::MaximumHandSize(size) => {
                let whose = self.possessive(rule.players);
                let change = match size {
                    HandSize::Set(n) => number(n),
                    HandSize::Plus(n) => {
                        let verb = if n < 0 { "reduced" } else { "increased" };
                        format!("{verb} by {}", number(n.unsigned_abs()))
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
            // "You may play lands from your graveyard." A library's lands are played from its
            // top: "You may play lands from the top of your library."
            Governed::PlayLandsFrom(zone) => {
                let place = match zone {
                    crate::Zone::Exile => "exile".to_owned(),
                    crate::Zone::Library => {
                        format!("the top of {} library", self.possessive(rule.players))
                    }
                    crate::Zone::Hand
                    | crate::Zone::Battlefield
                    | crate::Zone::Graveyard
                    | crate::Zone::Stack
                    | crate::Zone::Nowhere
                    | crate::Zone::Merged
                    | crate::Zone::Command => format!(
                        "{} {}",
                        self.possessive(rule.players),
                        super::filters::zone_name(zone)
                    ),
                };
                return format!("{who} may play lands from {place}");
            }
            // "You may cast creature spells from the top of your library."
            Governed::CastFromLibraryTop(filter) => {
                let spells = self.noun(filter, Kind::Spell).every(Kind::Spell, true);
                let whose = self.possessive(rule.players);
                return format!("{who} may cast {spells} from the top of {whose} library");
            }
            Governed::AlternativeCost { .. } => return self.alternative_cost(rule, &who),
            Governed::SpendAsAnyColor(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                return format!(
                    "{who} may spend mana as though it were mana of any color to activate abilities of {permanents}"
                );
            }
            Governed::MustBlock(_)
            | Governed::MustBeBlocked(_)
            | Governed::BeBlocked(_)
            | Governed::BlockedBy { .. }
            | Governed::BlocksOnly { .. }
            | Governed::BlocksIfAble { .. }
            | Governed::AttackDespiteDefender(_)
            | Governed::AssignsCombatDamage { .. }
            | Governed::MustAttack(_)
            | Governed::AttacksPlayerIfAble(_)
            | Governed::Goaded
            | Governed::Alone { .. }
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_) => return self.combat_rule(rule.what, &who),
        };
        match (rule.when, rule.what) {
            (When::Never, _) => format!("{who} can't {what}"),
            (When::OnlyAsSorcery, _) => {
                format!("{who} can {what} only any time {they} could cast a sorcery")
            }
            (When::AsInstant, Governed::ActivateLoyaltyAbilities(_)) => {
                format!("{who} may {what} any time {they} could cast an instant")
            }
            (When::AsInstant, _) => format!("{who} may {what} as though they had flash"),
            (When::AsUsual, _) => format!("{who} {what} as usual"),
            (When::Optionally, _) => format!("{who} may choose not to {what}"),
        }
    }

    /// "Target creature blocks it if able", said with its duration where an effect starts it
    /// ([`Self::change_rule`]).
    fn blocks_if_able(&mut self, what: Governed) -> String {
        let Governed::BlocksIfAble {
            blockers,
            attackers,
        } = what
        else {
            return String::new();
        };
        let verb = if self.is_plural(blockers) {
            "block"
        } else {
            "blocks"
        };
        let blockers = self.objects(blockers);
        format!("{blockers} {verb} {} if able", self.objects(attackers))
    }

    /// A combat requirement, restriction or cost to attack, said of the creatures it is about
    /// or, of a cost to attack, of the players `who` it protects: "All creatures able to block
    /// this creature do so.", "No more than one creature can attack each combat."
    fn combat_rule(&mut self, what: Governed, who: &str) -> String {
        match what {
            Governed::MustBlock(objects) => {
                let attackers = self.objects(objects);
                format!("all creatures able to block {attackers} do so")
            }
            Governed::MustBeBlocked(objects) => {
                let attackers = self.objects(objects);
                format!("{attackers} must be blocked if able")
            }
            Governed::BeBlocked(objects) => {
                let attackers = self.objects(objects);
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
                let blockers = self.objects(blockers);
                let attackers = self.creatures_matching(*attackers);
                format!("{blockers} can block only {attackers}")
            }
            Governed::AttackDespiteDefender(objects) => self.attack_despite_defender(objects, ""),
            Governed::MustAttack(objects) => {
                let verb = if self.is_plural(objects) {
                    "attack"
                } else {
                    "attacks"
                };
                format!("{} {verb} each combat if able", self.objects(objects))
            }
            what @ Governed::BlocksIfAble { .. } => self.blocks_if_able(what),
            // "Those tokens attack each opponent if able", of the players for the creature's
            // owner.
            Governed::AttacksPlayerIfAble(objects) => {
                let verb = if self.is_plural(objects) {
                    "attack"
                } else {
                    "attacks"
                };
                format!("{} {verb} {who} if able", self.objects(objects))
            }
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
            Governed::SpellCap { .. }
            | Governed::CastSpells(_)
            | Governed::CastNamed(_)
            | Governed::CastFromZone { .. }
            | Governed::EnterFromZone { .. }
            | Governed::TakeStep(_)
            | Governed::ActivateLoyaltyAbilities(_)
            | Governed::Block(_)
            | Governed::UntapInUntapStep(_)
            | Governed::BlockAnyNumber(_)
            | Governed::Attack { .. }
            | Governed::AttackOrBlock(_)
            | Governed::ActivateAbilities { .. }
            | Governed::Counter(_)
            | Governed::PreventDamage
            | Governed::SpellCosts { .. }
            | Governed::AbilityCosts(_)
            | Governed::AlternativeCost { .. }
            | Governed::Player(_)
            | Governed::MaximumHandSize(_)
            | Governed::ExtraLandPlays(_)
            | Governed::PlayLandsFrom(_)
            | Governed::CastFromLibraryTop(_)
            | Governed::SpendAsAnyColor(_)
            | Governed::LegendRule(_) => unreachable!("a combat rule"),
        }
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

    /// Renders a cost change with the affected spells as the subject.
    fn spell_cost_change(
        &mut self,
        spells: Filter,
        change: SpellCost,
        players: Players,
        who: &str,
    ) -> String {
        if matches!(
            change,
            SpellCost::MoreBy(&Amount::Tally(
                Players::You,
                crate::Tally::SpellsCast,
                crate::Span::ThisTurn,
            ))
        ) && spells == Filter::Any
            && players == Players::EachPlayer
        {
            return "each spell a player casts costs {1} more to cast for each other spell that player has cast this turn".to_owned();
        }
        let cast = match players {
            Players::EachPlayer => String::new(),
            Players::You => "you cast".to_owned(),
            Players::EachOpponent => "your opponents cast".to_owned(),
            Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::EachOther(_) => format!("{who} casts"),
        };
        let mut noun = if spells == Filter::Chosen(crate::ChosenKind::CardName) {
            let mut noun = self.noun(Filter::Any, Kind::Spell);
            noun.prepend_suffix("with the chosen name".to_owned());
            noun
        } else {
            self.noun(spells, Kind::Spell)
        };
        // "Spells you cast from your graveyard": the zone follows the caster.
        let from = match spells.cast_zone() {
            None => String::new(),
            Some(crate::Zone::Exile) => "from exile".to_owned(),
            Some(zone) => {
                let whose = self.possessive(players);
                format!("from {whose} {}", super::filters::zone_name(zone))
            }
        };
        let cast = [cast, from];
        let cast: Vec<&str> = (cast.iter().map(String::as_str))
            .filter(|part| !part.is_empty())
            .collect();
        if !cast.is_empty() {
            noun.prepend_suffix(cast.join(" "));
        }
        match change {
            SpellCost::More(n) => {
                format!("{} cost {{{n}}} more to cast", noun.plural(Kind::Spell))
            }
            SpellCost::Less(n) => {
                format!("{} cost {{{n}}} less to cast", noun.plural(Kind::Spell))
            }
            SpellCost::MoreBy(amount) => {
                let amount = self.amount(*amount);
                format!(
                    "{} cost {{X}} more to cast, where X is {amount}",
                    noun.plural(Kind::Spell)
                )
            }
            SpellCost::LessBy(amount) => {
                let less = self.less_by(*amount, "cast");
                format!("{} cost {less}", noun.plural(Kind::Spell))
            }
            SpellCost::LessMana(mana) => format!(
                "{} cost {} less to cast",
                noun.plural(Kind::Spell),
                super::words::mana_text(*mana)
            ),
            SpellCost::AtLeast(n) => {
                let n = number(n);
                format!(
                    "each {} that would cost less than {n} mana to cast costs \
                     {n} mana to cast",
                    noun.singular(Kind::Spell)
                )
            }
            SpellCost::PerExtraTarget(_) => unreachable!("the load check keeps it on the spell"),
        }
    }

    /// An alternative cost a rule gives: "you may cast spells from your hand without paying
    /// their mana costs", or "you may pay {1} rather than pay the mana cost for creature
    /// spells you cast".
    fn alternative_cost(&mut self, rule: &RuleChange, who: &str) -> String {
        let Governed::AlternativeCost { spells, from, cost } = rule.what else {
            unreachable!("an alternative cost");
        };
        let players = rule.players;
        let noun = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        if cost != crate::mana::ManaCost::NONE {
            let caster = if players == Players::You {
                "you"
            } else {
                "they"
            };
            let price = super::words::mana_text(cost);
            return format!(
                "{who} may pay {price} rather than pay the mana cost for {noun} {caster} cast"
            );
        }
        let place = match from {
            None => String::new(),
            Some(crate::Zone::Exile) => " from exile".to_owned(),
            Some(zone) => {
                let whose = self.possessive(players);
                let zone = match zone {
                    crate::Zone::Graveyard => "graveyard",
                    crate::Zone::Library => "library",
                    crate::Zone::Hand
                    | crate::Zone::Battlefield
                    | crate::Zone::Exile
                    | crate::Zone::Stack
                    | crate::Zone::Nowhere
                    | crate::Zone::Merged
                    | crate::Zone::Command => "hand",
                };
                format!(" from {whose} {zone}")
            }
        };
        let timing = if rule.when == When::AsInstant {
            " and as though they had flash"
        } else {
            ""
        };
        let who = if rule.when == When::AsInstant && players == Players::EachPlayer {
            "any player"
        } else {
            who
        };
        format!("{who} may cast {noun}{place} without paying their mana costs{timing}")
    }

    /// What a spell's own static ability makes it cost: "this spell costs {1} less to cast for
    /// each creature on the battlefield".
    ///
    /// `spells` asks what the spell itself targets, if anything ([`Filter::Targets`]): "this
    /// spell costs {1} less to cast if it targets a creature with flying".
    pub(super) fn own_spell_cost(&mut self, spells: Filter, change: SpellCost) -> String {
        let cost = self.own_spell_cost_change(change);
        if let Filter::Targets { what, only } = spells {
            format!(
                "{cost} if it targets {}",
                self.targeted_by_spell(*what, only)
            )
        } else {
            cost
        }
    }

    fn own_spell_cost_change(&mut self, change: SpellCost) -> String {
        match change {
            SpellCost::More(n) => format!("this spell costs {{{n}}} more to cast"),
            SpellCost::Less(n) => format!("this spell costs {{{n}}} less to cast"),
            SpellCost::MoreBy(amount) => {
                let amount = self.amount(*amount);
                format!("this spell costs {{X}} more to cast, where X is {amount}")
            }
            SpellCost::LessBy(amount) => {
                format!("this spell costs {}", self.less_by(*amount, "cast"))
            }
            SpellCost::LessMana(mana) => format!(
                "this spell costs {} less to cast",
                super::words::mana_text(*mana)
            ),
            SpellCost::AtLeast(n) => {
                let n = number(n);
                format!("this spell costs at least {n} mana to cast")
            }
            SpellCost::PerExtraTarget(cost) => format!(
                "this spell costs {} more to cast for each target beyond the first",
                super::words::mana_text(*cost)
            ),
        }
    }

    /// "{1} less to cast for each [object]", or "{X} less to cast, where X is [amount]".
    pub(super) fn less_by(&mut self, amount: Amount, action: &str) -> String {
        match amount {
            Amount::Count(objects) => {
                let mut each = self.one_of_counted(*objects);
                // "for each creature on the battlefield", where no controller names the zone.
                if matches!(
                    objects,
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        ..
                    }
                ) && !each.contains(" control")
                {
                    each.push_str(" on the battlefield");
                }
                format!("{{1}} less to {action} for each {each}")
            }
            Amount::Counters(objects, kind) => format!(
                "{{1}} less to {action} for each {} counter on {}",
                kind.name(),
                self.objects(objects)
            ),
            Amount::AllCounters(objects) => format!(
                "{{1}} less to {action} for each counter on {}",
                self.objects(*objects)
            ),
            other @ (Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Times(..)
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::Blockers { .. }
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::ManaValue(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::Speed(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::ColorsSpent
            | Amount::ManaSpent(_)
            | Amount::PlayerCounters(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }) => {
                format!("{{X}} less to {action}, where X is {}", self.amount(other))
            }
        }
    }

    /// "All permanents you control phase out" ([CR 702.26b]): the permanents are the subject.
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    pub(super) fn phase_out(&mut self, objects: Objects) -> String {
        let phase = if self.is_plural(objects) {
            "phase"
        } else {
            "phases"
        };
        format!("{} {phase} out", self.objects(objects))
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
                "it".to_owned()
            }
        } else {
            self.objects(objects)
        };
        format!("{subject} {verb} untap during {their} controller's next untap step")
    }

    /// Renders goading ([`Effect::Goad`](crate::Effect::Goad)): "goad target creature".
    pub(super) fn goad(&mut self, objects: Objects) -> String {
        format!("goad {}", self.objects(objects))
    }

    /// Renders a change to a permanent's prepared designation.
    pub(super) fn set_prepared(&mut self, objects: Objects, prepared: bool) -> String {
        let verb = if self.is_plural(objects) {
            "become"
        } else {
            "becomes"
        };
        let designation = if prepared { "prepared" } else { "unprepared" };
        format!("{} {verb} {designation}", self.objects(objects))
    }

    /// "This creature can't attack unless defending player controls an Island"
    /// ([CR 508.1c](https://yawgatog.com/resources/magic-rules/#R5081c)).
    fn attack_restriction(
        &mut self,
        attackers: Objects,
        unless_defender_controls: Option<Filter>,
        when: When,
    ) -> String {
        // "Creatures you control can't attack.": a rule about a set names it without "all".
        let creatures = if let Objects::All { filter, .. } = attackers {
            self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
        } else {
            self.objects(attackers)
        };
        let unless = unless_defender_controls.map_or(String::new(), |filter| {
            let permanent = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            format!(" unless defending player controls {permanent}")
        });
        match when {
            When::Never => format!("{creatures} can't attack{unless}"),
            When::OnlyAsSorcery | When::AsInstant | When::AsUsual | When::Optionally => {
                format!("{creatures} can attack only at a changed time")
            }
        }
    }
}
