//! Templates for what a player gets, loses or counts out: cards drawn, discarded and milled,
//! life, mana, counters, tokens, and permanents untapped.

mod combination;
mod counters;
mod exiled;
mod tokens;

use super::Ctx;
use super::filters::Kind;
use super::words::{list, mana_set, number, symbol};
use crate::characteristics::Types;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::{ManaColor, Term};

/// Which way it is rounded, where `count` is half the permanents that `filter` accepts and the
/// player who sacrifices them controls: "half the non-God creatures they control, rounded down".
fn half_of_theirs(sacrificer: Players, filter: Filter, count: Amount) -> Option<&'static str> {
    let Amount::Half {
        of:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter: counted,
            }),
        round_up,
    } = count
    else {
        return None;
    };
    let theirs = **players == Players::ThatPlayer || **players == sacrificer;
    (theirs && *counted == filter).then_some(if round_up { "up" } else { "down" })
}

/// Which way it is rounded, where `count` is half the cards in the hand of the player who
/// discards them: "target opponent discards half the cards in their hand, rounded up".
fn half_of_their_hand(discarder: Players, count: Amount) -> Option<&'static str> {
    let Amount::Half {
        of:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }),
        round_up,
    } = count
    else {
        return None;
    };
    (**players == discarder).then_some(if round_up { "up" } else { "down" })
}

/// Whether the filter asks for the greatest of its controller's permanents.
fn names_greatest(filter: Filter) -> bool {
    match filter {
        Filter::GreatestOfController(..) => true,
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
            let chosen = if other && count == Amount::Fixed(1) {
                // "Another creature or an artifact": the article of the first alternative
                // gives way to "another".
                let with_article = if let Filter::AnyOf(parts) = filter {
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
            } else {
                c.count_of(count, &one, &many)
            };
            // "Sacrifices a creature with the greatest power among creatures they control": the
            // one who sacrifices is the one who controls them, and no choice is mentioned.
            if names_greatest(filter) {
                chosen.replace(" that player controls", " they control")
            } else if player == Players::You || half_of_theirs(player, filter, count).is_some() {
                chosen
            } else {
                format!("{chosen} of their choice")
            }
        })]
    }

    /// "Discard two cards", or "discard your hand".
    pub(super) fn discard(&mut self, player: Players, count: Amount) -> Vec<String> {
        let hand = crate::effect::build::hand_of(&Players::You);
        let whole_hand =
            player == Players::You && matches!(count, Amount::Count(cards) if *cards == hand);
        let clause = if whole_hand {
            self.clause(player, ("discard", "discards"), |_| "your hand".to_owned())
        } else if matches!(
            count,
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }) if *players == player
        ) {
            self.clause(player, ("discard", "discards"), |_| "their hand".to_owned())
        } else if let Some(direction) = half_of_their_hand(player, count) {
            let whose = if player == Players::You {
                "your"
            } else {
                "their"
            };
            self.clause(player, ("discard", "discards"), |_| {
                format!("half the cards in {whose} hand, rounded {direction}")
            })
        } else {
            self.cards(player, ("discard", "discards"), count)
        };
        // A whole hand is several cards, whatever was drawn or discarded before.
        self.discarded = Some(self.plural || whole_hand);
        self.those_named = None;
        vec![clause]
    }

    /// "You may discard up to two cards".
    pub(super) fn discard_up_to(&mut self, player: Players, count: Amount) -> Vec<String> {
        self.may = true;
        let clause = self.clause(player, ("discard", "discards"), |c| {
            if count == Amount::Fixed(u8::MAX) {
                "any number of cards".to_owned()
            } else if count == Amount::Fixed(1) {
                "up to one card".to_owned()
            } else {
                format!("up to {}", c.count_of(count, "card", "cards"))
            }
        });
        self.plural = count != Amount::Fixed(1);
        self.discarded = Some(self.plural);
        self.those_named = None;
        vec![clause]
    }

    /// "Target player discards X cards at random".
    pub(super) fn discard_at_random(&mut self, player: Players, count: Amount) -> Vec<String> {
        let clause = self.cards(player, ("discard", "discards"), count);
        self.discarded = Some(self.plural);
        self.those_named = None;
        vec![format!("{clause} at random")]
    }

    /// "That player discards that card" when the choice named the hand's owner.
    pub(super) fn discard_named(&mut self, cards: Objects, player: Option<Players>) -> String {
        if player.is_none()
            && let Some(players) = Self::whole_hands(cards)
        {
            let clause = self.clause(players, ("discard", "discards"), |_| {
                "their hand".to_owned()
            });
            self.plural = true;
            self.discarded = Some(true);
            self.those_named = None;
            return clause;
        }
        let plural = self.is_plural(cards);
        let object = match (cards, self.those_named, plural) {
            (Objects::Those, None, false) => "that card".to_owned(),
            (Objects::Those, None, true) => "those cards".to_owned(),
            _ => self.objects(cards),
        };
        let clause = match player {
            Some(player) => self.clause(player, ("discard", "discards"), |_| object),
            None if plural => format!("the owners of {object} discard them"),
            None => format!("the owner of {object} discards it"),
        };
        self.plural = plural;
        self.discarded = Some(plural);
        self.those_named = None;
        clause
    }

    /// The objects affected individually, as in "to each creature" and
    /// "on each creature you control".
    pub(super) fn each_of(&mut self, objects: Objects) -> String {
        if let Objects::All { zone, filter } = objects {
            let kind = Kind::of_zone(zone);
            format!("each {}", self.noun(filter, kind).each_one(kind))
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
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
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
            | Amount::Counters(..)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentOnEntrants
            | Amount::ManaSpent(_)) => {
                format!("an amount of {} equal to {}", symbol(kind), c.amount(other))
            }
        })]
    }

    /// "Add four mana of any one color" or "Add two mana in any combination of colors".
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
            other @ (Amount::ThatMany
            | Amount::CountersPaid
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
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
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentOnEntrants
            | Amount::ManaSpent(_)) => format!("X mana {colors}, where X is {}", c.amount(other)),
        })]
    }

    /// "Add {R} or {G} for each Raccoon you control", "add two mana in any combination of {R}
    /// and/or {G}" or, of all five colors, "in any combination of colors".
    pub(super) fn add_mana_in_combination(
        &mut self,
        player: Players,
        amount: Amount,
        colors: crate::Colors,
    ) -> Vec<String> {
        if colors.0 == 0b1_1111 {
            let words = "in any combination of colors";
            return self.add_mana_with_color_choice(player, amount, words);
        }
        let symbols: Vec<String> = (ManaColor::ALL.iter().enumerate())
            .filter(|&(i, _)| colors.0 & (1 << i) != 0)
            .map(|(_, &color)| symbol(color).to_owned())
            .collect();
        if let Amount::Count(objects) = amount {
            vec![self.clause(player, ("add", "adds"), |c| {
                let each = c.one_of_counted(*objects);
                format!("{} for each {each}", list(&symbols, "or"))
            })]
        } else if let Amount::Fixed(n) = amount {
            let words = format!(
                "{} mana in any combination of {}",
                number(n),
                list(&symbols, "and/or")
            );
            vec![self.clause(player, ("add", "adds"), |_| words)]
        } else {
            let words = format!("in any combination of {}", list(&symbols, "and/or"));
            self.add_mana_with_color_choice(player, amount, &words)
        }
    }

    /// "Add one mana of any color", the kinds a mana ability's activator chooses from.
    pub(super) fn add_mana(&mut self, player: Players, mana: crate::ManaSet) -> Vec<String> {
        vec![self.clause(player, ("add", "adds"), |_| mana_set(mana))]
    }

    /// "Add {W}{U}", "add {B} for each Swamp you control" or "add {W}{W}, {W}{U}, or {U}{U}":
    /// the terms of the mana ability being written ([`crate::Ability::product`]).
    pub(super) fn add_product(&mut self, player: Players) -> Vec<String> {
        let terms = self.ability.map_or(&[][..], |a| a.product());
        // A product whose amounts say "instead" ([`Amount::If`]): what it makes without the
        // condition, then what it makes with it, as "Add {C}. If a card is exiled with Ugin's
        // Labyrinth, add {C}{C} instead."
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
                        | Amount::Carried
                        | Amount::ThoseOf(_)
                        | Amount::Count(_)
                        | Amount::Times(..)
                        | Amount::Plus(..)
                        | Amount::Difference(..)
                        | Amount::Sum(..)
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
                        | Amount::Counters(..)
                        | Amount::AllCounters(_)
                        | Amount::BasePower(_)
                        | Amount::OfEach(_)
                        | Amount::Life(_)
                        | Amount::Most(..)
                        | Amount::Fewest(..)
                        | Amount::Speed(_)
                        | Amount::StartingLife(_)
                        | Amount::Tally(..)
                        | Amount::TimesResolvedThisTurn
                        | Amount::SpellsCastBefore
                        | Amount::YourInstantsAndSorceriesCastBefore
                        | Amount::ModesChosen
                        | Amount::TimesReplicated
                        | Amount::TimesKicked
                        | Amount::CrewersThisTurn
                        | Amount::ColorsSpent
                        | Amount::ManaSpentFrom { .. }
                        | Amount::ManaSpentOnEntrants
                        | Amount::ManaSpent(_)
                        | Amount::PlayerCounters(..)
                        | Amount::PlayersWho(..)
                        | Amount::Devotion { .. }) => other,
                    };
                    (amount != Amount::Fixed(0)).then_some(Term { amount, ..*term })
                })
            };
            let without = self.product_text(pick(false));
            let with = self.product_text(pick(true));
            let first = self.clause(player, ("add", "adds"), |_| without.clone());
            let condition = self.condition(condition);
            // Oracle text puts "instead" after the mana when the kinds stay the same, as
            // "add two mana of any one color instead", and before it when they change, as
            // "instead add one mana of any color".
            let kinds = |take_then: bool| pick(take_then).map(|t| t.kinds).collect::<Vec<_>>();
            let second = if kinds(false) == kinds(true) {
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
        let text = self.product_text(terms.iter().copied());
        vec![self.clause(player, ("add", "adds"), |_| text.clone())]
    }

    /// "Your devotion to black", "your devotion to white and black" (CR 700.5).
    pub(super) fn devotion(&mut self, players: Players, colors: crate::Colors) -> String {
        let colors = super::words::list(&super::words::colors_in_pair_order(colors), "and");
        format!("{} devotion to {colors}", self.possessive(players))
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
        let whole = if let Amount::Life(players) = of {
            format!("{} life", self.possessive(players))
        } else {
            self.amount(of)
        };
        let direction = if round_up { "up" } else { "down" };
        format!("half {whole}, rounded {direction}")
    }

    /// One of two amounts ([`Amount::If`]) where no sentence says "instead" around it.
    pub(super) fn amount_if(&mut self, amount: Amount) -> String {
        let Amount::If {
            condition,
            then,
            otherwise,
        } = amount
        else {
            return self.amount(amount);
        };
        // The greater of an amount and a number: "2 or the greatest power among Dinosaurs you
        // control, whichever is greater".
        if let crate::Condition::Compare(left, crate::Comparison::AtLeast, right) = *condition
            && (left, right) == (*then, *otherwise)
            && matches!(right, Amount::Fixed(_))
        {
            let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
            return format!("{otherwise} or {then}, whichever is greater");
        }
        let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
        let condition = self.condition(*condition);
        format!("{then} if {condition}, or {otherwise} otherwise")
    }

    /// The terms of a product as Oracle text lists them: "{W}{U}", "{C} and one mana of any
    /// color".
    fn product_text(&mut self, terms: impl Iterator<Item = Term>) -> String {
        let mut parts: Vec<String> = Vec::new();
        for term in terms {
            let text = self.term(term);
            // Fixed symbols run together, as "{W}{U}" does.
            match parts.last_mut() {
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
                let kind = super::filters::Kind::Permanent;
                let what = self.noun(*filter, kind).indefinite(kind);
                return format!("{} mana of any type that {what} could produce", count(self));
            }
            crate::mana::Kinds::ColorsOfExiledWithThis => {
                return format!("{} mana of any of the exiled card's colors", count(self));
            }
            crate::mana::Kinds::IfExiledWithThis(color) => {
                return format!("{} if an exiled card is that color", symbol(color));
            }
            crate::mana::Kinds::CommanderIdentity => {
                return format!(
                    "{} mana of any color in your commander's color identity",
                    count(self)
                );
            }
            crate::mana::Kinds::Chosen => return super::chosen::mana(&count(self)),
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
                let each: Vec<String> = choices(&kinds, usize::from(n))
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
            let many = match count {
                Amount::Fixed(n) => number(n),
                other @ (Amount::X
                | Amount::ThatMany
                | Amount::CountersPaid
                | Amount::Carried
                | Amount::ThoseOf(_)
                | Amount::Count(_)
                | Amount::Times(..)
                | Amount::DividedBy { .. }
                | Amount::Half { .. }
                | Amount::Plus(..)
                | Amount::Difference(..)
                | Amount::Sum(..)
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
                | Amount::Counters(..)
                | Amount::AllCounters(_)
                | Amount::BasePower(_)
                | Amount::OfEach(_)
                | Amount::PlayerCounters(..)
                | Amount::Life(_)
                | Amount::Most(..)
                | Amount::Fewest(..)
                | Amount::PlayersWho(..)
                | Amount::Devotion { .. }
                | Amount::If { .. }
                | Amount::Speed(_)
                | Amount::StartingLife(_)
                | Amount::Tally(..)
                | Amount::TimesResolvedThisTurn
                | Amount::SpellsCastBefore
                | Amount::YourInstantsAndSorceriesCastBefore
                | Amount::ModesChosen
                | Amount::TimesReplicated
                | Amount::TimesKicked
                | Amount::CrewersThisTurn
                | Amount::ColorsSpent
                | Amount::ManaSpentFrom { .. }
                | Amount::ManaSpentOnEntrants
                | Amount::ManaSpent(_)) => c.amount(other),
            };
            format!("up to {many} {}", c.counted_objects(permanents))
        })]
    }
}

/// Every way to choose `n` of `kinds` with repeats, each in the order of `kinds` and the
/// choices in that order too: {W}{W}, {W}{U}, {U}{U}.
fn choices(kinds: &[ManaColor], n: usize) -> Vec<Vec<ManaColor>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for (i, &kind) in kinds.iter().enumerate() {
        for mut rest in choices(&kinds[i..], n - 1) {
            rest.insert(0, kind);
            out.push(rest);
        }
    }
    out
}

/// The one condition of a product whose terms' amounts are each fixed or one of two fixed
/// amounts under it ([`Amount::If`]); `None` for any other product.
fn instead_condition(terms: &[Term]) -> Option<crate::Condition> {
    let mut found = None;
    for term in terms {
        match term.amount {
            Amount::If {
                condition,
                then: Amount::Fixed(_),
                otherwise: Amount::Fixed(_),
            } => match found {
                None => found = Some(*condition),
                Some(seen) if seen == *condition => {}
                Some(_) => return None,
            },
            Amount::Fixed(_) => {}
            Amount::X
            | Amount::ThatMany
            | Amount::CountersPaid
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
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
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentOnEntrants
            | Amount::ManaSpent(_)
            | Amount::PlayerCounters(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. } => return None,
        }
    }
    found
}
