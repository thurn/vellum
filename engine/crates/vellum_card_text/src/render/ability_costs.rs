//! The wording of a change to what activating some abilities costs ([`AbilityCost`]): "enchanted
//! artifact's activated abilities cost {2} less to activate", "activated abilities of sources
//! with the chosen name cost {2} more to activate". And of what an ability says it costs less
//! itself.

use super::Ctx;
use super::filters::Kind;
use super::words::{mana_text, number};
use crate::{
    Ability, AbilityCost, AbilitySources, Amount, CostedAbilities, Filter, Objects, Players,
    Recipients, Zone,
};

/// "Foretelling cards from your hand can be done on any player's turn"
/// ([`crate::PlayerRules::FORETELL_ANY_TURN`]).
pub(super) fn foretells_any_turn(players: Players) -> String {
    let whose = if players == Players::You {
        "your hand"
    } else {
        "their hands"
    };
    format!("foretelling cards from {whose} can be done on any player's turn")
}

impl Ctx {
    /// A change to what other sources' activated abilities cost: "Enchanted artifact's
    /// activated abilities cost {2} less to activate. This effect can't reduce the mana in that
    /// cost to less than one mana." With `by`, they cost that amount less: "{X} less to activate,
    /// where X is Agatha's power". `who` names the players who activate them.
    #[allow(
        clippy::too_many_lines,
        reason = "one passage per kind of ability changed"
    )]
    pub(super) fn ability_cost_change(
        &mut self,
        cost: AbilityCost,
        by: Option<Amount>,
        who: &str,
    ) -> String {
        use std::fmt::Write as _;
        if let Some(costs) = cost.only.free_costs() {
            let pays = if who == "you" { "you may" } else { "they may" };
            return format!("{pays} pay {{0}} rather than pay {costs}");
        }
        if matches!(cost.only, CostedAbilities::Plot | CostedAbilities::Foretell) {
            let whose = if who == "you" {
                "your hand"
            } else {
                "their hands"
            };
            let (n, way) = if cost.more > 0 {
                (cost.more, "more")
            } else {
                (cost.less, "less")
            };
            let change = mana_text(crate::ManaCost::generic(n));
            let verb = if cost.only == CostedAbilities::Plot {
                "plotting"
            } else {
                "foretelling"
            };
            return format!("{verb} cards from {whose} costs {change} {way}");
        }
        if cost.only == CostedAbilities::FirstForetellEachTurn {
            let foretell = if who == "you" {
                "foretell"
            } else {
                "foretells"
            };
            // Foretelling costs {2} (see CR 702.143a), so {2} less is said as {0}.
            let costs = if cost.less >= 2 {
                "{0}".to_owned()
            } else if cost.more > 0 {
                format!("{} more", mana_text(crate::ManaCost::generic(cost.more)))
            } else {
                format!("{} less", mana_text(crate::ManaCost::generic(cost.less)))
            };
            return format!("the first card {who} {foretell} each turn costs {costs} to foretell");
        }
        if cost.only == CostedAbilities::FirstEachTurn {
            return self.first_ability_cost_change(cost, by, who);
        }
        if let (CostedAbilities::FirstTargetingOwnCreature, Some(filter)) =
            (cost.only, cost.targeting)
        {
            return self.first_targeting_cost_change(cost, *filter, who);
        }
        if let (CostedAbilities::Equip, AbilitySources::Matching(source), Some(filter), None) =
            (cost.only, cost.sources, cost.targeting, by)
            && crate::continuous::names_maker(&source)
        {
            return self.own_equip_cost_change(cost, filter);
        }
        let mut abilities = self.activated_abilities_of(cost.sources, who);
        let kind = match cost.only {
            CostedAbilities::Any
            | CostedAbilities::Plot
            | CostedAbilities::Foretell
            | CostedAbilities::FirstEachTurn
            | CostedAbilities::FirstForetellEachTurn
            | CostedAbilities::FirstTargetingOwnCreature
            | CostedAbilities::FreeCycling
            | CostedAbilities::WithSymbols(_)
            | CostedAbilities::FirstPowerUpFree => None,
            CostedAbilities::Equip => Some("equip abilities"),
            CostedAbilities::Exhaust => Some("exhaust abilities"),
            CostedAbilities::Ninjutsu => Some("ninjutsu abilities"),
            CostedAbilities::Cycling => Some("cycling abilities"),
            CostedAbilities::Boast => Some("boast abilities"),
            CostedAbilities::Loyalty => Some("loyalty abilities"),
            CostedAbilities::PowerUp => Some("power-up abilities"),
        };
        if let Some(kind) = kind {
            abilities = abilities
                .replace("activated abilities", "abilities")
                .replace("abilities", kind);
        }
        if let Some(filter) = cost.targeting {
            let target = if crate::continuous::names_maker(filter) {
                self.objects(Objects::This)
            } else {
                self.noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            };
            let _ = write!(abilities, " that target {target}");
        }
        // An equip, ninjutsu, cycling, boast or loyalty ability is no mana ability, so nothing is said of those.
        let never_mana = matches!(
            cost.only,
            CostedAbilities::Equip
                | CostedAbilities::Ninjutsu
                | CostedAbilities::Cycling
                | CostedAbilities::Boast
                | CostedAbilities::Loyalty
        );
        // Every player's abilities of every source are just "activated abilities", with the
        // exception for mana abilities after the cost.
        let everyones = cost.sources == AbilitySources::Any
            && who == "each player"
            && kind.is_none()
            && cost.targeting.is_none()
            && by.is_none()
            && cost.min_mana == 0;
        if everyones {
            "activated abilities".clone_into(&mut abilities);
        } else if !cost.mana_abilities && !never_mana {
            abilities.push_str(" that aren't mana abilities");
        }
        let mut text = if let Some(amount) = by {
            format!("{abilities} cost {}", self.less_of(amount, cost.targeting))
        } else {
            let (change, way) = if cost.more > 0 {
                (cost.more, "more")
            } else {
                (cost.less, "less")
            };
            let change = mana_text(crate::ManaCost::generic(change));
            format!("{abilities} cost {change} {way} to activate")
        };
        if everyones && !cost.mana_abilities {
            text.push_str(" unless they're mana abilities");
        }
        if cost.min_mana > 0 {
            let mana = number(cost.min_mana);
            let _ = write!(
                text,
                ". This effect can't reduce the mana in that cost to less than {mana} mana"
            );
        }
        text
    }

    /// "This ability costs {X} less to activate, where ...", of an ability that has a cost
    /// reduction.
    pub(super) fn reduction_sentence(&mut self, ability: &Ability, text: &mut String) {
        use std::fmt::Write as _;
        let aimed = match ability.aimed_cost_reduction() {
            Some(&Amount::ColorsOf(Objects::Target(spec))) => {
                Some((spec, "{1} less to activate for each color of".to_owned()))
            }
            Some(&Amount::Counters(Objects::Target(spec), kind)) => Some((
                spec,
                format!("{{1}} less to activate for each {} counter on", kind.name()),
            )),
            Some(&Amount::Power(Objects::Target(spec))) => Some((
                spec,
                "{X} less to activate, where X is the power of".to_owned(),
            )),
            _ => None,
        };
        if let Some((spec, less)) = aimed
            && let Some(target) = ability.targets().get(spec.index())
        {
            // "The creature it targets": whose it is goes without saying.
            let phrase = self.target_phrase(*target);
            let noun = phrase.strip_prefix("target ").unwrap_or(&phrase);
            let noun = noun.strip_suffix(" you control").unwrap_or(noun);
            let _ = write!(text, " This ability costs {less} the {noun} it targets.");
            return;
        }
        if let Some((generic, filter)) = ability.target_reduction()
            && ability.reduces_for_all_targets()
        {
            let count = ability.targets().iter().map(|spec| spec.count).sum();
            let kind = Kind::Permanent;
            let noun = self.noun(*filter, kind);
            let targeted = if count == 1 {
                noun.indefinite(kind)
            } else {
                format!("{} {}", number(count), noun.plural(kind))
            };
            let _ = write!(
                text,
                " This ability costs {{{generic}}} less to activate if it targets {targeted}."
            );
        } else if let Some((generic, filter)) = ability.target_reduction() {
            let creature = Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: *filter,
            });
            let targeted = self.targeted_by_spell(creature, false);
            let _ = write!(
                text,
                " This ability costs {{{generic}}} less to activate if it targets {targeted}."
            );
        }
        if let Some(amount) = ability.cost_reduction() {
            let reduction = self.less_by(*amount, "activate");
            let _ = write!(text, " This ability costs {reduction}.");
        }
        if let Some(reduction) = ability.mana_reduction() {
            let condition = self.condition(reduction.condition);
            let _ = write!(
                text,
                " This ability costs {} less to activate if {condition}.",
                super::words::mana_text(reduction.mana)
            );
        }
    }

    /// "{1} less to activate for each Dragon you control", or "for each +1/+1 counter on it": a
    /// reduction by an amount, which is a number of the target if `targeting` says one
    /// ([`crate::RuleChange::ability_costs_less_by`]).
    fn less_of(&mut self, amount: Amount, targeting: Option<&Filter>) -> String {
        let Some(&filter) = targeting else {
            return self.less_by(amount, "activate");
        };
        if let Amount::Counters(_, kind) = amount {
            return format!(
                "{{1}} less to activate for each {} counter on it",
                kind.name()
            );
        }
        if matches!(amount, Amount::ColorsOf(_)) {
            return "{1} less to activate for each of its colors".to_owned();
        }
        let target = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        format!("{{X}} less to activate, where X is that {target}'s power")
    }

    /// "The first activated ability of an artifact you activate each turn costs {2} less to
    /// activate" ([`CostedAbilities::FirstEachTurn`]).
    fn first_ability_cost_change(
        &mut self,
        cost: AbilityCost,
        by: Option<Amount>,
        who: &str,
    ) -> String {
        let change = if let Some(amount) = by {
            self.less_by(amount, "activate")
        } else if cost.more > 0 {
            let more = mana_text(crate::ManaCost::generic(cost.more));
            format!("{more} more to activate")
        } else {
            let less = mana_text(crate::ManaCost::generic(cost.less));
            format!("{less} less to activate")
        };
        let activate = if who == "you" {
            "activate"
        } else {
            "activates"
        };
        format!(
            "the first activated ability of an artifact {who} {activate} each turn costs \
             {change}"
        )
    }

    /// "The first activated ability you activate during your turn that targets a creature you
    /// control costs {2} less to activate" ([`CostedAbilities::FirstTargetingOwnCreature`]).
    fn first_targeting_cost_change(
        &mut self,
        cost: AbilityCost,
        filter: Filter,
        who: &str,
    ) -> String {
        let less = mana_text(crate::ManaCost::generic(cost.less));
        let target = (self.noun(filter, Kind::Permanent)).indefinite(Kind::Permanent);
        let (activate, whose) = if who == "you" {
            ("activate", "your")
        } else {
            ("activates", "their")
        };
        format!(
            "the first activated ability {who} {activate} during {whose} turn that targets \
             {target} costs {less} less to activate"
        )
    }

    /// What an Equipment says of its own equip ability's cost for some targets: "this Equipment's
    /// equip ability costs {2} less to activate if it targets a colorless creature".
    fn own_equip_cost_change(&mut self, cost: AbilityCost, filter: &Filter) -> String {
        let equipment = self.objects(Objects::This);
        let (change, way) = if cost.more > 0 {
            (cost.more, "more")
        } else {
            (cost.less, "less")
        };
        let change = mana_text(crate::ManaCost::generic(change));
        let target = self
            .noun(*filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!(
            "{equipment}'s equip ability costs {change} {way} to activate if it targets {target}"
        )
    }

    /// The activated abilities of the sources a rule change names: "enchanted artifact's
    /// activated abilities", "activated abilities of creatures you control", "abilities you
    /// activate". `who` names the players who activate them.
    pub(super) fn activated_abilities_of(&mut self, sources: AbilitySources, who: &str) -> String {
        match sources {
            AbilitySources::PowerUp if who == "each player" => "power-up abilities".to_owned(),
            AbilitySources::PowerUp => format!("power-up abilities {who} activate"),
            AbilitySources::ChosenPermanent => {
                format!("activated abilities of {}", self.chosen_permanent())
            }
            AbilitySources::AttachedTo => {
                let permanent = self.objects(Objects::AttachedTo);
                format!("{permanent}'s activated abilities")
            }
            AbilitySources::Matching(filter) if crate::continuous::names_maker(&filter) => {
                let permanent = self.objects(Objects::This);
                format!("{permanent}'s activated abilities")
            }
            AbilitySources::Matching(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("activated abilities of {permanents}")
            }
            AbilitySources::Others(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("activated abilities of other {permanents}")
            }
            AbilitySources::GraveyardMatching(filter) => {
                let kind = Kind::Card(None);
                let cards = self.noun(*filter, kind).plural(kind);
                format!("activated abilities of {cards} in your graveyard")
            }
            AbilitySources::InZone(zone) => {
                format!("activated abilities of {}", cards_in(zone))
            }
            AbilitySources::Any if who == "each opponent" => {
                "abilities your opponents activate".to_owned()
            }
            AbilitySources::Any => format!("abilities {who} activate"),
            AbilitySources::Named(_) => {
                "activated abilities of sources with the chosen name".to_owned()
            }
        }
    }
}

/// "Cards in graveyards": every card in a zone that is one for each player.
pub(super) fn cards_in(zone: Zone) -> String {
    let zone = match zone {
        Zone::Graveyard => "graveyards",
        Zone::Hand => "hands",
        Zone::Library => "libraries",
        Zone::Battlefield => "the battlefield",
        Zone::Stack => "the stack",
        Zone::Exile => "exile",
        Zone::Command => "the command zone",
        Zone::Nowhere | Zone::Merged | Zone::Outside | Zone::Ante => {
            unreachable!("no card names this zone")
        }
    };
    format!("cards in {zone}")
}
