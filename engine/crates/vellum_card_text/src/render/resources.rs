//! Templates for what a player gets, loses or counts out: cards drawn, discarded and milled,
//! life, mana, counters, tokens, and permanents untapped.

mod amount_if;
mod combination;
mod counters;
mod discards;
mod exiled;
mod halves;
mod read_mana;
mod tokens;

use amount_if::instead_condition;
pub(in crate::render) use halves::part_name;
use halves::{fraction_of_theirs, half_of_theirs};
use read_mana::more_of_that_type;

use super::Ctx;
use super::filters::Kind;
use super::words::{list, mana_set, number, symbol};
use crate::characteristics::Types;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::mana::{ManaColor, Term};

/// Whether the filter asks for the greatest of its controller's permanents.
fn names_greatest(filter: Filter) -> bool {
    match filter {
        Filter::GreatestOfController(..) | Filter::LeastOfController(..) => true,
        Filter::All(parts) => parts.iter().any(|&part| names_greatest(part)),
        _ => false,
    }
}

impl Ctx {
    /// "Sacrifice two creatures", "each player sacrifices a creature of their choice", and "sacrifice
    /// another creature or an artifact". With `other` and one permanent, the article of the first
    /// alternative gives way to "another".
    pub(super) fn sacrifice_chosen(
        &mut self,
        player: Players,
        filter: Filter,
        count: Amount,
        distinct_types: Types,
        other: bool,
    ) -> Vec<String> {
        vec![self.clause(player, ("sacrifice", "sacrifices"), |c| {
            let kind = Kind::Permanent;
            if !distinct_types.is_empty() {
                let types = [
                    Types::CREATURE,
                    Types::ARTIFACT,
                    Types::ENCHANTMENT,
                    Types::LAND,
                    Types::PLANESWALKER,
                    Types::BATTLE,
                ];
                let names: Vec<_> = types
                    .into_iter()
                    .filter(|&ty| distinct_types.contains(ty))
                    .map(|ty| c.noun(Filter::Types(ty), kind).indefinite(kind))
                    .collect();
                return list(&names, "and");
            }
            let noun = c.noun(filter, kind);
            let (one, many) = (noun.singular(kind), noun.plural(kind));
            c.sacrificed = Some(one.clone());
            c.sacrificed_this = false;
            let chosen = if other && count == Amount::Fixed(1) {
                // "Another creature or an artifact": the article of the first alternative
                // gives way to "another".
                // "Another creature or artifact": card types share the one "another".
                let with_article = if let Filter::AnyOf(parts) = filter
                    && !parts.iter().all(|part| matches!(part, Filter::Types(_)))
                {
                    let each: Vec<String> = parts
                        .iter()
                        .map(|&part| c.noun(part, kind).indefinite(kind))
                        .collect();
                    list(&each, "or")
                } else {
                    noun.indefinite(kind)
                };
                let rest = with_article
                    .split_once(' ')
                    .map_or(one.as_str(), |(_, r)| r);
                format!("another {rest}")
            } else if let Some(direction) = half_of_theirs(player, filter, count) {
                let controls = if player == Players::You {
                    "you"
                } else {
                    "they"
                };
                format!(
                    "half the {many} {controls} control of {} choice, rounded {direction}",
                    if player == Players::You {
                        "your"
                    } else {
                        "their"
                    }
                )
            } else if let Some((divisor, direction)) = fraction_of_theirs(player, filter, count) {
                let controls = if player == Players::You {
                    "you"
                } else {
                    "they"
                };
                format!(
                    "{} the {many} {controls} control of {} choice, rounded {direction}",
                    halves::part_name(divisor),
                    if player == Players::You {
                        "your"
                    } else {
                        "their"
                    }
                )
            } else {
                c.count_of(count, &one, &many)
            };
            // "Sacrifices a creature with the greatest power among creatures they control": the
            // one who sacrifices is the one who controls them, and no choice is mentioned.
            if names_greatest(filter) {
                c.of_the_sacrificer(chosen)
            } else if player == Players::You
                || half_of_theirs(player, filter, count).is_some()
                || fraction_of_theirs(player, filter, count).is_some()
            {
                chosen
            } else {
                // "A creature of their choice for each creature put into your graveyard".
                match chosen.split_once(" for each ") {
                    Some((one, each)) => format!("{one} of their choice for each {each}"),
                    // "A creature of their choice that attacked or blocked this turn".
                    None => match chosen.split_once(" that attacked ") {
                        Some((one, when)) => format!("{one} of their choice that attacked {when}"),
                        None => format!("{chosen} of their choice"),
                    },
                }
            }
        })]
    }

    /// The objects affected individually, as in "to each creature" and
    /// "on each creature you control".
    pub(super) fn each_of(&mut self, objects: Objects) -> String {
        if let Objects::All { zone, filter } = objects {
            let kind = Kind::of_zone(zone);
            format!("each {}", self.noun(filter, kind).each_one(kind))
        } else if let Objects::And(&one @ Objects::All { .. }, &other @ Objects::All { .. }) =
            objects
        {
            // "Each permanent and each suspended card".
            format!("{} and {}", self.each_of(one), self.each_of(other))
        } else if let Objects::Target(n) = objects
            && self.target_is_plural(n)
        {
            // "Each of up to two target creatures": each target takes all of it. The same
            // targets said again are "them".
            let said = self.objects(objects);
            format!("each of {said}")
        } else {
            self.objects(objects)
        }
    }

    /// "Add {R}. Until end of turn, you don't lose this mana as steps and phases end."
    pub(super) fn add_mana_kept(
        &mut self,
        player: Players,
        kind: ManaColor,
        amount: Amount,
        until: crate::Duration,
    ) -> Vec<String> {
        let mut clauses = self.add_mana_of_kind(player, kind, amount);
        clauses.push(super::abilities::firebending::kept_until(until));
        clauses
    }

    /// "Add {G}{G}", or "add an amount of {G} equal to its power".
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) fn add_mana_of_kind(
        &mut self,
        player: Players,
        kind: ManaColor,
        amount: Amount,
    ) -> Vec<String> {
        vec![self.clause(player, ("add", "adds"), |c| match amount {
            Amount::Fixed(n) => symbol(kind).repeat(usize::from(n)),
            // "If the creature ... is dealt excess damage this way, add that much {R}."
            Amount::ExcessDamage(_) if c.excess_named => format!("that much {}", symbol(kind)),
            Amount::AllCounters(on) => {
                format!("{} for each counter on {}", symbol(kind), c.objects(*on))
            }
            other @ (Amount::X
            | Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::TimesReplicated
            | Amount::SacrificedForSpell
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::TimesKicked
            | Amount::TimesKickedOf(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ActivationManaFrom(_)
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::UpkeepManaSpent(_)
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)) => {
                format!("an amount of {} equal to {}", symbol(kind), c.amount(other))
            }
        })]
    }

    /// "Add four mana of any one color" or "Add two mana in any combination of colors".
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) fn add_mana_with_color_choice(
        &mut self,
        player: Players,
        amount: Amount,
        colors: &str,
    ) -> Vec<String> {
        vec![self.clause(player, ("add", "adds"), |c| match amount {
            Amount::Fixed(1) => "one mana of any color".to_owned(),
            Amount::Fixed(n) => format!("{} mana {colors}", number(n)),
            Amount::X => format!("X mana {colors}"),
            Amount::Carried => format!("that much mana {colors}"),
            other @ (Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::TimesReplicated
            | Amount::SacrificedForSpell
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::TimesKicked
            | Amount::TimesKickedOf(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ActivationManaFrom(_)
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::UpkeepManaSpent(_)
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)) => format!("X mana {colors}, where X is {}", c.amount(other)),
        })]
    }

    /// "Add three mana in any combination of its colors" ([`crate::ManaInColorsOf`]).
    pub(super) fn add_mana_in_colors_of(&mut self, mana: crate::ManaInColorsOf) -> Vec<String> {
        let whose = super::words::possessive(&self.objects(mana.colors_of));
        let words = format!("in any combination of {whose} colors");
        self.add_mana_with_color_choice(mana.player, mana.count, &words)
    }

    /// "Add one mana of any color", the kinds a mana ability's activator chooses from.
    pub(super) fn add_mana(&mut self, player: Players, mana: crate::ManaSet) -> Vec<String> {
        vec![self.clause(player, ("add", "adds"), |_| mana_set(mana))]
    }

    /// "Add {W}{U}", "add {B} for each Swamp you control" or "add {W}{W}, {W}{U}, or {U}{U}":
    /// the terms of the mana ability being written ([`crate::Ability::product`]).
    #[allow(clippy::too_many_lines, reason = "one pattern per amount")]
    pub(super) fn add_product(&mut self, player: Players) -> Vec<String> {
        let terms = self.ability.map_or(&[][..], |a| a.product());
        if terms == Term::DOUBLE_UNSPENT {
            let words = "the amount of each type of unspent mana you have";
            return vec![self.clause(player, ("double", "doubles"), |_| words.to_owned())];
        }
        // A product whose amounts say "instead" ([`Amount::If`]): what it makes without the
        // condition, then with it, as "Add {C}. If ..., add {C}{C} instead."
        if let Some(condition) = instead_condition(terms) {
            let pick = |take_then: bool| {
                terms.iter().filter_map(move |term| {
                    let amount = match term.amount {
                        Amount::If {
                            then, otherwise, ..
                        } => {
                            if take_then {
                                *then
                            } else {
                                *otherwise
                            }
                        }
                        other @ (Amount::Fixed(_)
                        | Amount::X
                        | Amount::ThatMany
                        | Amount::CountersPaid
                        | Amount::TotalPowerPaid
                        | Amount::KeptOnTop
                        | Amount::NontokensExiledThisWay
                        | Amount::DestroyedMatching(_)
                        | Amount::SacrificedMatching(_)
                        | Amount::PowerExiledMatching(_)
                        | Amount::Votes(_)
                        | Amount::DestroyedThisWay
                        | Amount::ManaValueDestroyed
                        | Amount::Carried
                        | Amount::ThoseOf(_)
                        | Amount::ShuffledFor(_)
                        | Amount::DiscardedThisWayBy(_)
                        | Amount::LifePaidThisWayBy(_)
                        | Amount::Count(_)
                        | Amount::Times(..)
                        | Amount::Plus(..)
                        | Amount::Difference(..)
                        | Amount::AbsoluteDifference(..)
                        | Amount::Sum(..)
                        | Amount::DividedBy { .. }
                        | Amount::Half { .. }
                        | Amount::Fraction { .. }
                        | Amount::Greatest(..)
                        | Amount::Least(..)
                        | Amount::Distinct(..)
                        | Amount::Party(_)
                        | Amount::Power(_)
                        | Amount::Toughness(_)
                        | Amount::Devoured(_)
                        | Amount::DevouredMatching(..)
                        | Amount::TimesMutated(_)
                        | Amount::CastsOfCommander(_)
                        | Amount::Divided { .. }
                        | Amount::DividedEvenly { .. }
                        | Amount::PlayersAttacked
                        | Amount::UnspentMana(_)
                        | Amount::UnspentManaOf(..)
                        | Amount::ExcessDamage(_)
                        | Amount::GreatestSharingCreatureType(_)
                        | Amount::AbilitiesAmong(..)
                        | Amount::UnlockedDoors(_)
                        | Amount::MatchingManaValues(_)
                        | Amount::AllPlayerCounters(_)
                        | Amount::ManaValue(_)
                        | Amount::TotalToxic(_)
                        | Amount::ColorsOf(_)
                        | Amount::ChosenColorsOf(_)
                        | Amount::CreatureTypesOf(_)
                        | Amount::AtMost(..)
                        | Amount::Counters(..)
                        | Amount::AllCounters(_)
                        | Amount::BasePower(_)
                        | Amount::OfEach(_)
                        | Amount::Life(_)
                        | Amount::Most(..)
                        | Amount::Fewest(..)
                        | Amount::Speed(_)
                        | Amount::CompletedDungeonsDistinct(_)
                        | Amount::PlayerCount(_)
                        | Amount::PlayersLost
                        | Amount::NotedLifeTotal(_)
                        | Amount::StartingLife(_)
                        | Amount::CommanderCasts(_)
                        | Amount::GreatestCommanderManaValue(_)
                        | Amount::IdentityColors(_)
                        | Amount::Tally(..)
                        | Amount::TimesResolvedThisTurn
                        | Amount::SpellsCastBefore
                        | Amount::YourInstantsAndSorceriesCastBefore
                        | Amount::InstantsAndSorceriesCastBefore
                        | Amount::GreatestDamageThisTurn
                        | Amount::ModesChosen
                        | Amount::TriggeringX
                        | Amount::TriggeringTargets
                        | Amount::PermanentAndSpellColorsThisTurn
                        | Amount::ChosenNumber
                        | Amount::TimesReplicated
                        | Amount::SacrificedForSpell
                        | Amount::NotedOnSpell(_)
                        | Amount::TwoToTheX
                        | Amount::TimesKicked
                        | Amount::TimesKickedOf(_)
                        | Amount::DamageTakenThisTurn(_)
                        | Amount::DamageTakenFromThisTurn { .. }
                        | Amount::DamageBySourceThisTurn(_)
                        | Amount::AttacksThisTurn(_)
                        | Amount::DamageDealtByThisToPlayerThisTurn(_)
                        | Amount::AsCast(_)
                        | Amount::CrewersThisTurn
                        | Amount::ColorsSpent
                        | Amount::ColorsSpentOf(_)
                        | Amount::ActivationColorsSpent
                        | Amount::ActivationManaFrom(_)
                        | Amount::ManaSpentFrom { .. }
                        | Amount::ManaSpentFromType { .. }
                        | Amount::SnowManaSpent
                        | Amount::UpkeepManaSpent(_)
                        | Amount::ManaSpentOnEntrants
                        | Amount::WereAttached(_)
                        | Amount::WerePermanents(_)
                        | Amount::BushidoPoints(_)
                        | Amount::ColorSpent(..)
                        | Amount::ManaSpent(_)
                        | Amount::PlayerCounters(..)
                        | Amount::PlayersWithMore(..)
                        | Amount::PlayersWithAtLeastMore(..)
                        | Amount::PlayersWho(..)
                        | Amount::Devotion { .. }
                        | Amount::ManaSymbols { .. }) => other,
                    };
                    (amount != Amount::Fixed(0)).then_some(Term { amount, ..*term })
                })
            };
            let without = self.product_text(pick(false));
            let with = self.product_text(pick(true));
            let first = self.clause(player, ("add", "adds"), |_| without.clone());
            let condition = self.condition(condition);
            // "Add two mana of any one color instead" where the kinds stay the same, but "instead
            // add one mana of any color" where they change.
            let kinds = |take_then: bool| pick(take_then).map(|t| t.kinds).collect::<Vec<_>>();
            let second = if let Some(n) = more_of_that_type(terms) {
                // The type is chosen once: "add three mana of that type instead".
                format!(
                    "if {condition}, add {} mana of that type instead",
                    number(n)
                )
            } else if kinds(false) == kinds(true) {
                format!("if {condition}, add {with} instead")
            } else {
                format!("if {condition}, instead add {with}")
            };
            return vec![first, second];
        }
        if let [first, _, ..] = terms
            && matches!(first.kinds, crate::mana::Kinds::IfExiledWithThis(_))
        {
            return vec![self.each_exiled_color(player)];
        }
        if terms == crate::mana::Term::EACH_COLOR_AMONG_YOUR_PERMANENTS {
            return vec![self.each_color_among_yours(player)];
        }
        if terms == crate::mana::Term::EACH_MONOCOLORED_COLOR {
            return vec![self.each_monocolored_color(player)];
        }
        if terms == crate::mana::Term::LAST_NOTED_AMOUNTS {
            let noted = format!("{}'s last noted type and amount of mana", self.this);
            return vec![self.clause(player, ("add", "adds"), |_| noted.clone())];
        }
        let mut text = self.product_text(terms.iter().copied());
        // "Add {U} or {C}{U}."
        if let [first, rest @ ..] = terms
            && matches!(first.kinds, crate::mana::Kinds::Optional(_))
        {
            text = format!("{} or {text}", self.product_text(rest.iter().copied()));
        }
        let add = self.clause(player, ("add", "adds"), |_| text.clone());
        let chooses = (self.wording).is_some_and(|wording| wording.asks_to_choose_the_color());
        if chooses
            || terms
                .iter()
                .any(|term| term.kinds == crate::mana::Kinds::DevotionColor)
        {
            return vec!["choose a color".to_owned(), add];
        }
        vec![add]
    }

    /// An amount divided by a printed divisor, rounded down.
    pub(super) fn divided_amount(&mut self, of: Amount, by: u8) -> String {
        format!(
            "{} divided by {}, rounded down",
            self.amount(of),
            number(by)
        )
    }

    /// "Half [amount], rounded up" ([`Amount::Half`]).
    pub(super) fn half(&mut self, of: Amount, round_up: bool) -> String {
        self.fraction(of, 2, round_up)
    }

    /// "A third of [amount], rounded up" ([`Amount::Fraction`]).
    pub(super) fn fraction(&mut self, of: Amount, divisor: u8, round_up: bool) -> String {
        let whole = if let Amount::Life(players) = of {
            format!("{} life", self.possessive(players))
        } else {
            self.amount(of)
        };
        let direction = if round_up { "up" } else { "down" };
        let part = part_name(divisor);
        format!("{part} {whole}, rounded {direction}")
    }

    /// A product's terms as Oracle text lists them: "{W}{U}", "{C} and one mana of any color".
    fn product_text(&mut self, terms: impl Iterator<Item = Term>) -> String {
        let mut parts: Vec<String> = Vec::new();
        for term in terms {
            let text = self.term(term);
            // Fixed symbols run together, as "{W}{U}" does.
            match parts.last_mut() {
                Some(last) if term.amount == Amount::CountersPaid => {
                    *last = format!("{last}, then add an additional {text}");
                }
                Some(last)
                    if last.ends_with('}') && text.starts_with('{') && !text.contains(' ') =>
                {
                    last.push_str(&text);
                }
                _ => parts.push(text),
            }
        }
        parts.join(" and ")
    }

    /// One term of a mana ability's product ([`Term`]).
    #[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
    fn term(&mut self, term: Term) -> String {
        let count = |this: &mut Self| {
            if let Amount::Fixed(n) = term.amount {
                number(n)
            } else {
                this.amount(term.amount)
            }
        };
        let bits = match term.kinds {
            crate::mana::Kinds::Fixed(bits) => bits,
            crate::mana::Kinds::CouldProduce(filter) => {
                let count = count(self);
                return self.mana_others_could_produce(&count, "type", *filter);
            }
            crate::mana::Kinds::ColorsCouldProduce(filter) => {
                let count = count(self);
                return self.mana_others_could_produce(&count, "color", *filter);
            }
            crate::mana::Kinds::CommanderIdentity => {
                return commander_colors(&count(self));
            }
            crate::mana::Kinds::ColorsOfExiledWithThis => {
                return format!("{} mana of any of the exiled card's colors", count(self));
            }
            crate::mana::Kinds::ColorsOfThis => {
                return format!("{} mana of any of {}'s colors", count(self), self.this);
            }
            crate::mana::Kinds::ColorsOfMatchingInGraveyard(filter) => {
                let count = count(self);
                return self.mana_among_graveyard(&count, *filter);
            }
            crate::mana::Kinds::ColorsAmong(filter) => {
                let count = count(self);
                return self.mana_among_permanents(&count, *filter);
            }
            crate::mana::Kinds::IfExiledWithThis(color) => {
                return format!("{} if an exiled card is that color", symbol(color));
            }
            crate::mana::Kinds::IfControlsColor(color) => {
                return format!("{} if you control a permanent of that color", symbol(color));
            }
            crate::mana::Kinds::DifferentColors => {
                return format!("{} mana of different colors", count(self));
            }
            crate::mana::Kinds::DeckColors => {
                return format!("{} mana of either of the circled colors", count(self));
            }
            crate::mana::Kinds::Chosen => return super::chosen::mana(&count(self)),
            crate::mana::Kinds::LastNoted => {
                return format!("{} mana of {}'s last noted type", count(self), self.this);
            }
            crate::mana::Kinds::LastNotedOf(color) => {
                return format!("as much {} as {} noted last", symbol(color), self.this);
            }
            crate::mana::Kinds::Optional(color) => return symbol(color).to_owned(),
            crate::mana::Kinds::DevotionColor => {
                return "an amount of mana of that color equal to your devotion to that color"
                    .to_owned();
            }
        };
        let mut kinds: Vec<ManaColor> = ManaColor::ALL
            .into_iter()
            .filter(|&color| bits & (1 << color.index()) != 0)
            .collect();
        // Two colors in the order their hybrid symbol has them, as a filter land lists its
        // choices: "{G}{G}, {G}{U}, or {U}{U}".
        if matches!(
            kinds.as_slice(),
            [ManaColor::White, ManaColor::Red | ManaColor::Green]
                | [ManaColor::Blue, ManaColor::Green]
        ) {
            kinds.reverse();
        }
        if let Some(said) = self.chosen_color_term(term.amount, term.uniform && bits == 0b1_1111) {
            return said;
        }
        if let Some(said) = self.counted_removal_term(term, &kinds) {
            return said;
        }
        match (term.amount, kinds.as_slice()) {
            (Amount::Fixed(n), [kind]) => symbol(*kind).repeat(usize::from(n)),
            (Amount::Fixed(n), _) if term.uniform => mana_set(crate::ManaSet {
                colors: bits,
                amount: n,
            }),
            // Each unit of its own kind: every choice, as "{W}{W}, {W}{U}, or {U}{U}" lists.
            (Amount::Fixed(n), _) => {
                if let Some(phrase) = combination::phrase(n, &kinds) {
                    return phrase;
                }
                let each: Vec<String> = combination::every(&kinds, usize::from(n))
                    .iter()
                    .map(|choice| choice.iter().map(|&k| symbol(k)).collect::<String>())
                    .collect();
                super::words::list(&each, "or")
            }
            (Amount::Count(objects), [kind]) => {
                format!(
                    "{} for each {}",
                    symbol(*kind),
                    self.one_of_counted(*objects)
                )
            }
            (Amount::Counters(on, counter), [kind]) => {
                format!("{} {}", symbol(*kind), self.for_each_counter(on, counter))
            }
            (Amount::AllCounters(on), [kind]) => {
                format!(
                    "{} for each counter on {}",
                    symbol(*kind),
                    self.objects(*on)
                )
            }
            // "X mana in any combination of colors", for the {X} of the ability's cost.
            (Amount::X, [_, _, ..]) if !term.uniform => format!(
                "X mana in any combination of {}",
                combination::choices(&kinds)
            ),
            // "X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power".
            (other, [_, _, ..]) if !term.uniform => format!(
                "X mana in any combination of {}, where X is {}",
                combination::choices(&kinds),
                self.amount(other)
            ),
            // Every choice of one color, as "X mana of any one color, where X is ...".
            (other, _) if term.uniform && bits == 0b1_1111 => {
                format!("X mana of any one color, where X is {}", self.amount(other))
            }
            (other, _) => format!(
                "an amount of {} equal to {}",
                kinds
                    .iter()
                    .map(|&k| symbol(k))
                    .collect::<Vec<_>>()
                    .join(" or "),
                self.amount(other)
            ),
        }
    }

    /// "Untap up to two lands".
    pub(super) fn untap_up_to(
        &mut self,
        player: Players,
        count: Amount,
        permanents: Objects,
    ) -> Vec<String> {
        vec![self.clause(player, ("untap", "untaps"), |c| {
            let many = if c.says_x(count) {
                "X".to_owned()
            } else if let Amount::Fixed(n) = count {
                number(n)
            } else {
                c.amount(count)
            };
            format!("up to {many} {}", c.counted_objects(permanents))
        })]
    }
}

/// What [`crate::mana::Kinds::CommanderIdentity`] says after its count.
fn commander_colors(count: &str) -> String {
    format!("{count} mana of any color in your commander's color identity")
}
