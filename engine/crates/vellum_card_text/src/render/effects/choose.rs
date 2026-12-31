//! What an effect that has a player choose objects says: "choose a creature you control",
//! "search your library for a card", "choose an artifact and a creature ..., then sacrifice
//! the rest".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{list, number, types as type_words, with_article};
use crate::CounterKind;
use crate::characteristics::{Keywords, Types};
use crate::effect::{Amount, Condition, Effect, Objects, PickLimit, Players};
use crate::effect::{ChoiceEffect, Regeneration};
use crate::filter::Filter;
use vellum_card::KeepEffect;

/// What an effect whose controller makes every player's keep choices says.
pub(in crate::render) const YOU_CHOOSE: &str = "you choose the permanents for each player";

impl Ctx {
    fn keep_by_power(&mut self, players: Players, among: Filter, limit: u8) -> String {
        self.clause(players, ("choose", "chooses"), |ctx| {
            let pool = ctx.noun(among, Kind::Permanent).plural(Kind::Permanent);
            let control = if players == Players::You { "you control" } else { "they control" };
            let sacrifice = ctx.verb("sacrifice", "sacrifices");
            format!("any number of {pool} {control} with total power {limit} or less, then {sacrifice} all other {pool} {control}")
        })
    }

    /// "That player chooses up to two creatures they control, then sacrifices the rest.", "Each
    /// player chooses three permanents they control, then sacrifices the rest."
    fn keep_number(&mut self, players: Players, among: Filter, count: &str) -> String {
        self.clause(players, ("choose", "chooses"), |ctx| {
            let kind = Kind::Permanent;
            let pool = ctx.noun(among, kind).plural(kind);
            let control = if players == Players::You {
                "you control"
            } else {
                "they control"
            };
            let sacrifice = ctx.verb("sacrifice", "sacrifices");
            format!("{count} {pool} {control}, then {sacrifice} the rest")
        })
    }

    /// "Each player puts a vow counter on a creature they control and sacrifices the rest."
    pub(in crate::render) fn counter_and_rest(
        &mut self,
        players: Players,
        among: Filter,
        kind: crate::CounterKind,
    ) -> String {
        self.clause(players, ("put", "puts"), |ctx| {
            let one = ctx.noun(among, Kind::Permanent).indefinite(Kind::Permanent);
            let control = if players == Players::You {
                "you control"
            } else {
                "they control"
            };
            let counter = crate::render::words::with_article(kind.name());
            let sacrifice = ctx.verb("sacrifice", "sacrifices");
            format!("{counter} counter on {one} {control} and {sacrifice} the rest")
        })
    }

    /// "Each player chooses ..., then sacrifices the rest", or "..., destroy the rest".
    pub(super) fn keep(&mut self, keep: KeepEffect) -> Vec<String> {
        let (chosen_by_you, clauses) = match keep {
            KeepEffect::ByPower {
                players,
                among,
                limit,
            } => {
                return vec![self.keep_by_power(players, among, limit)];
            }
            KeepEffect::UpTo {
                player,
                filter,
                count,
            } => {
                return vec![self.keep_number(player, filter, &format!("up to {}", number(count)))];
            }
            KeepEffect::Exactly {
                players,
                among,
                count,
            } => {
                return vec![self.keep_number(players, among, &number(count))];
            }
            KeepEffect::ByType {
                players,
                among,
                types,
                chosen_by_you,
            } => {
                let choose = self.keep_by_type(players, among, types);
                let sacrifice = if players == Players::You {
                    "sacrifice"
                } else {
                    "sacrifices"
                };
                let clause = format!("{choose}, then {sacrifice} the rest");
                (chosen_by_you, vec![clause])
            }
            KeepEffect::DestroyRestByType {
                players,
                among,
                types,
                chosen_by_you,
            } => {
                let choose = self.keep_by_type(players, among, types);
                (chosen_by_you, vec![choose, "destroy the rest".to_owned()])
            }
        };
        let mut clauses = clauses;
        if chosen_by_you {
            clauses.insert(1, YOU_CHOOSE.to_string());
        }
        clauses
    }

    /// "Each opponent chooses an artifact and a creature from among the nonland permanents
    /// they control", before what becomes of the rest.
    pub(super) fn keep_by_type(
        &mut self,
        players: Players,
        among: Filter,
        categories: &[Types],
    ) -> String {
        let choices = categories
            .iter()
            .map(|&category| with_article(&list(&type_words(category), "or")))
            .collect::<Vec<_>>();
        let choices = list(&choices, "and");
        self.clause(players, ("choose", "chooses"), |ctx| {
            let control = if players == Players::You {
                "you control"
            } else {
                "they control"
            };
            let kind = Kind::Permanent;
            let pool = ctx.noun(among, kind).plural(kind);
            match (among, categories) {
                (Filter::Any, [_]) => format!("{choices} {control}"),
                (Filter::Types(pool_types), [category]) if pool_types == *category => {
                    format!("{choices} {control}")
                }
                (Filter::Any, _) => format!("from among the {pool} {control} {choices}"),
                _ => format!("{choices} from among the {pool} {control}"),
            }
        })
    }

    /// "Choose a creature you control", which later instructions name as "it".
    pub(in crate::render) fn choose(
        &mut self,
        player: Players,
        among: Objects,
        optional: bool,
    ) -> Vec<String> {
        self.may |= optional;
        let clause = self.clause(player, ("choose", "chooses"), |c| c.one_of(among));
        self.plural = false;
        // The controller says which one opponent chooses (see CR 608.2d).
        match clause.strip_prefix("each opponent ") {
            Some(rest) if player == Players::EachOpponent => vec![format!("an opponent {rest}")],
            _ => vec![clause],
        }
    }

    /// "Remove all mire counters from a land that a mire counter was put onto with this artifact but
    /// that a mire counter has not been removed from with this artifact": the choice of one, said
    /// with what is done to it. Only one that has such a counter can be chosen (CR 608.2d), which
    /// the text leaves out.
    pub(in crate::render) fn all_counters_from_one_noted(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::Matching(
                        &Objects::NotedByThisStill(noted),
                        Filter::All([filter, Filter::WithCounter(Some(has))]),
                    ),
                optional: false,
                hidden: false,
                ..
            },
            Effect::RemoveCounters {
                objects: Objects::Those,
                kind: Some(kind),
                count: crate::Amount::AllCounters(Objects::Those),
                up_to: false,
            },
        ] = effects
        else {
            return None;
        };
        if noted != kind || *has != kind {
            return None;
        }
        let one = self
            .noun(*filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let (kind, this) = (kind.name(), &self.this);
        let counter = format!("{} counter", crate::render::words::with_article(kind));
        Some(vec![format!(
            "remove all {kind} counters from {one} that {counter} was put onto with {this} but \
             that {counter} has not been removed from with {this}"
        )])
    }

    /// "Search your library and graveyard for five cards" (a pick for a search), or "choose two
    /// cards from among the cards in your hand", which later instructions name as "them".
    #[allow(clippy::too_many_lines, reason = "one block for each shape of choice")]
    pub(super) fn choose_cards(
        &mut self,
        player: Players,
        among: Objects,
        count: crate::Amount,
        (limit, prompt): (PickLimit, crate::prompt::Prompt),
    ) -> Vec<String> {
        if let PickLimit::Payable(each) = limit {
            return self.choose_and_pay(player, among, *each);
        }
        self.those_yours = own_cards(among);
        if let PickLimit::OnePerValue(quality) = limit {
            self.plural = true;
            self.chosen_among = Some(among);
            self.chosen_by_value = true;
            let value = quality.singular();
            let chooses = match player {
                Players::You => "choose".to_owned(),
                _ => format!("{} chooses", self.player(player)),
            };
            let (among, one) = match among {
                Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter,
                } => {
                    let noun = self.noun(filter, Kind::Permanent);
                    let among = format!("{} on the battlefield", noun.plural(Kind::Permanent));
                    (among, noun.indefinite(Kind::Permanent))
                }
                _ => (self.objects(among), "one".to_owned()),
            };
            return vec![format!(
                "for each different {value} among {among}, {chooses} {one} with that {value}"
            )];
        }
        if let (
            PickLimit::OneOfEachInOrder | PickLimit::MostOfEach,
            Objects::Matching(&from, Filter::AnyOf(kinds)),
        ) = (limit, among)
        {
            self.plural = true;
            let and = if limit == PickLimit::MostOfEach {
                "and"
            } else {
                "then"
            };
            // One opponent, whom the controller picks as the effect applies.
            if player == Players::EachOpponent {
                let from = self.objects(from);
                let kinds = self.one_of_each_kind(kinds, and);
                return vec![format!("an opponent chooses {kinds} from among {from}")];
            }
            return vec![self.clause(player, ("choose", "chooses"), |c| {
                let from = c.objects(from);
                format!("{} from among {from}", c.one_of_each_kind(kinds, and))
            })];
        }
        if limit.is_up_to() {
            self.plural = true;
            if let Some(clauses) = self.choose_up_to_permanents(player, among, count, limit) {
                return clauses;
            }
            return vec![self.clause(player, ("choose", "chooses"), |c| {
                let named = among;
                let among = c.objects(among);
                let among = among.strip_prefix("all ").unwrap_or(&among);
                if let (PickLimit::OneOfEach, Objects::Matching(&from, Filter::AnyOf(kinds))) =
                    (limit, named)
                {
                    let from = c.objects(from);
                    format!("{} from among {from}", c.one_of_each_kind(kinds, "and/or"))
                } else if limit == PickLimit::DifferentNames {
                    format!("any number of {among} with different names")
                } else if let PickLimit::Distinct(quality) = limit {
                    format!(
                        "any number of {among} with different {}s",
                        quality.singular()
                    )
                } else if count == crate::Amount::Fixed(u8::MAX) {
                    // "Any number of other nonland permanents".
                    let among = match named {
                        Objects::Other(_) => c.several(named, false),
                        _ => among.to_owned(),
                    };
                    format!("any number of {among}")
                } else if count == crate::Amount::Paid(crate::PaidAmount::TimesKicked) {
                    // "Choose up to X creatures ..., where X is the number of times this
                    // spell was kicked".
                    let this = &c.this;
                    format!("up to X {among}, where X is the number of times {this} was kicked")
                } else if count == crate::Amount::Paid(crate::PaidAmount::CountersPaid) {
                    // "Choose up to that many creatures tapped this way".
                    format!("up to that many {among}")
                } else {
                    let (total, where_x) = if let PickLimit::UpToTotal(stat, total) = limit {
                        let (bound, where_x) = c.total_bound(*total);
                        (
                            format!(" with total {} {bound} or less", stat.name()),
                            where_x,
                        )
                    } else {
                        (String::new(), String::new())
                    };
                    let count = c.count_of(count, "one", "");
                    format!("up to {count} from among {among}{total}{where_x}")
                }
            })];
        }
        let clause = if prompt.purpose == crate::Purpose::Search {
            self.clause(player, ("search", "searches"), |c| {
                let cards = c.count_of(count, "card", "cards");
                format!("{} for {cards}", c.objects(among))
            })
        } else {
            self.clause(player, ("choose", "chooses"), |c| {
                let cards = c.count_of(count, "card", "cards");
                let among_said = c.objects(among);
                // "Choose four nonenchantment permanents you don't control": permanents are
                // no cards.
                if player == Players::You
                    && matches!(
                        among,
                        Objects::All {
                            zone: crate::Zone::Battlefield,
                            ..
                        }
                    )
                    && let crate::Amount::Fixed(n @ 2..) = count
                {
                    let n = super::super::words::number(n);
                    let permanents = among_said.strip_prefix("all ").unwrap_or(&among_said);
                    return format!("{n} {permanents}");
                }
                // "Each player chooses three nonland permanents they control".
                if player != Players::You
                    && let crate::Amount::Fixed(n @ 2..) = count
                {
                    let controls = format!(" {} controls", c.player(player));
                    if let Some(permanents) = among_said.strip_suffix(&controls) {
                        let n = super::super::words::number(n);
                        let permanents = permanents.strip_prefix("all ").unwrap_or(permanents);
                        return format!("{n} {permanents} they control");
                    }
                }
                // "Choose two cards in your hand drawn this turn": the set is a kind of card
                // in a hand, said without "from among the cards".
                match among_said.strip_prefix("the cards ") {
                    Some(rest) if matches!(among, Objects::DrawnThisTurn(_)) => {
                        format!("{cards} {rest}")
                    }
                    _ => format!("{cards} from among {among_said}"),
                }
            })
        };
        self.plural = !matches!(count, crate::Amount::Fixed(1));
        vec![clause]
    }

    /// "Choose up to one creature", after which the others are "the rest". `None` for any
    /// other choice.
    fn choose_up_to_permanents(
        &mut self,
        player: Players,
        among: Objects,
        count: Amount,
        limit: PickLimit,
    ) -> Option<Vec<String>> {
        let Objects::All {
            zone: crate::Zone::Battlefield,
            filter,
        } = among
        else {
            return None;
        };
        let Amount::Fixed(n @ 1..=254) = count else {
            return None;
        };
        if limit != PickLimit::UpTo {
            return None;
        }
        self.chosen_among = Some(among);
        Some(vec![self.clause(player, ("choose", "chooses"), |c| {
            let noun = c.noun(filter, Kind::Permanent);
            let noun = if n == 1 {
                let one = noun.indefinite(Kind::Permanent);
                one.split_once(' ')
                    .map_or(one.clone(), |(_, noun)| noun.to_owned())
            } else {
                noun.plural(Kind::Permanent)
            };
            format!("up to {} {noun}", super::super::words::number(n))
        })])
    }

    /// Objects but the ones the instruction before acted on: "all other Nightmare tokens you
    /// control" than the token just created, "all other nonland permanents" than those chosen,
    /// and of another zone "... other than those".
    pub(in crate::render) fn except_those(&mut self, objects: Objects) -> String {
        if self.chosen_among == Some(objects) {
            if self.chosen_by_value
                && let Objects::All { filter, .. } = objects
            {
                // "Destroy each creature not chosen this way".
                let one = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                return format!("each {one} not chosen this way");
            }
            return "the rest".to_owned();
        }
        if let Objects::All {
            zone: crate::Zone::Battlefield,
            filter,
        } = objects
        {
            let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            return format!("all other {noun}");
        }
        format!("{} other than those", self.objects(objects))
    }

    /// "Choose a creature card in your graveyard at random", which later instructions name as
    /// "it".
    pub(super) fn choose_at_random(&mut self, among: Objects) -> Vec<String> {
        let clause = self.clause(Players::You, ("choose", "chooses"), |c| {
            // "If there are four or more cards exiled with this artifact, choose one of them at
            // random": the ability's condition has just named them.
            if among == Objects::ExiledWithThis
                && let Some(Condition::Compare(Amount::Count(Objects::ExiledWithThis), ..)) =
                    c.ability.and_then(|ability| ability.condition())
            {
                return "one of them at random".to_owned();
            }
            // "Choose an exiled card used to craft this artifact at random".
            if among == Objects::ExiledWithThis && c.crafted {
                return format!("an exiled card used to craft {} at random", c.this);
            }
            // "A card at random exiled with this enchantment": "at random" follows the noun.
            if among == Objects::ExiledWithThis {
                return format!("a card at random exiled with {}", c.this);
            }
            format!("{} at random", c.one_of(among))
        });
        self.plural = false;
        vec![clause]
    }

    /// "Choose X cards at random from among [the objects]", where no instruction after it
    /// makes one sentence with the choice (`Renderer::chosen_at_random`).
    pub(super) fn choose_randoms(&mut self, among: Objects, count: Amount) -> Vec<String> {
        let clause = self.clause(Players::You, ("choose", "chooses"), |c| {
            let count = c.count_of(count, "object", "objects");
            format!("{count} at random from among {}", c.each_of(among))
        });
        self.plural = true;
        vec![clause]
    }

    /// "[This] deals X damage to any target. You gain life equal to the damage dealt, but not more
    /// life than the player's life total before the damage was dealt, the planeswalker's loyalty
    /// before the damage was dealt, or the creature's toughness": what the one target had is saved
    /// before the damage, and the life gained is the lesser of that and the damage dealt. Drain
    /// Life.
    fn drained(&mut self, count: Amount, body: &Effect) -> Option<String> {
        let Amount::Sum(
            &Amount::Life(Players::Target(player)),
            &Amount::Sum(
                &Amount::Toughness(Objects::Target(creature)),
                &Amount::Sum(
                    &Amount::Counters(Objects::Target(walker), CounterKind::Loyalty),
                    // A battle, which the words leave uncapped.
                    &Amount::Times(_, &Amount::Counters(Objects::Target(_), CounterKind::Defense)),
                ),
            ),
        ) = count
        else {
            return None;
        };
        let Effect::Sequence(
            &[
                dealt @ Effect::DealDamage { .. },
                Effect::GainLife {
                    player: Players::You,
                    amount,
                },
            ],
        ) = *body
        else {
            return None;
        };
        if player != creature || player != walker {
            return None;
        }
        // "Not more than the amount of {B} spent on X" is one more limit, the last one taken.
        let (gained, spent) = match amount {
            Amount::Difference(
                gained,
                Amount::Difference(
                    again,
                    spent @ Amount::Paid(crate::PaidAmount::ColorSpentOnX(_)),
                ),
            ) if gained == *again => (*gained, Some(**spent)),
            _ => (amount, None),
        };
        if gained
            != Amount::Difference(
                &Amount::ThatMany,
                &Amount::Difference(&Amount::ThatMany, &Amount::Carried),
            )
        {
            return None;
        }
        let than = match spent {
            Some(spent) => format!("than {}, ", self.amount(spent)),
            None => "life than ".to_owned(),
        };
        let dealt = self.effect_clauses(&dealt).join(" ");
        Some(format!(
            "{dealt}. you gain life equal to the damage dealt, but not more {than}the \
             player's life total before the damage was dealt, the planeswalker's loyalty before \
             the damage was dealt, or the creature's toughness"
        ))
    }

    /// "Discard two cards, then draw two cards. For each nonland card discarded this way,
    /// create a token": the number is kept across the draw. Elsewhere the body says "that
    /// many" of the number itself.
    pub(super) fn with_saved_count(&mut self, count: Amount, body: &Effect) -> Vec<String> {
        if let Some(clauses) = Self::catch_up_draws(count, body) {
            return clauses;
        }
        if let Some(clause) = self.drained(count, body) {
            return vec![clause];
        }
        if let Amount::Count(&Objects::Matching(&Objects::Discarded, filter)) = count
            && let Effect::Sequence(
                [
                    first @ ..,
                    Effect::CreateTokens {
                        player,
                        token,
                        count: Amount::Carried,
                        arrival,
                    },
                ],
            ) = *body
        {
            let mut clauses: Vec<_> = (first.iter())
                .flat_map(|step| self.effect_clauses(step))
                .collect();
            let kind = super::super::filters::Kind::Card(None);
            let card = self.noun(filter, kind).indefinite(kind);
            let card = card.split_once(' ').map_or(card.as_str(), |(_, noun)| noun);
            let create = self.create_tokens(*player, token, Amount::Fixed(1), *arrival);
            clauses.push(format!("for each {card} discarded this way, {create}"));
            return clauses;
        }
        self.effect_clauses(body)
    }

    /// "Return X cards at random from your graveyard to your hand": the choice and the move
    /// are one sentence.
    pub(in crate::render) fn several_at_random_returned(
        &mut self,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseRandomUpTo {
                among:
                    Objects::InZoneOf {
                        zone,
                        players,
                        filter: Filter::Any,
                    },
                count,
            },
            Effect::ReturnToHand(Objects::Those),
        ) = (choose, next)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let cards = c.count_of(count, "card", "cards");
            let from = c.possessive(*players);
            let to = if *players == Players::You {
                "your hand"
            } else {
                "its owner's hand"
            };
            let zone = super::super::filters::zone_name(zone);
            format!("{cards} at random from {from} {zone} to {to}")
        }))
    }

    pub(super) fn add_random_missing_counter(
        &mut self,
        objects: Objects,
        kinds: &[crate::CounterKind],
    ) -> Vec<String> {
        let names: Vec<_> = kinds.iter().map(|kind| kind.name().to_owned()).collect();
        let choices = list(&names, "and");
        let permanent = self.each_of(objects);
        vec![
            format!(
                "choose a kind of counter at random that {permanent} doesn't have on it from among {choices}"
            ),
            format!("put a counter of that kind on {permanent}"),
        ]
    }

    pub(super) fn add_counter_of_choice(
        &mut self,
        objects: Objects,
        kinds: &[crate::counter::CounterKind],
    ) -> Vec<String> {
        if kinds.is_empty() {
            let permanent = self.each_of(objects);
            return vec![
                format!("choose a counter on {permanent}"),
                "put an additional counter of that kind on that permanent".to_owned(),
            ];
        }
        let names: Vec<String> = kinds.iter().map(|kind| kind.name().to_owned()).collect();
        let which = super::super::words::list(&names, "or");
        vec![self.clause(Players::You, ("put", "puts"), |c| {
            format!("your choice of a {which} counter on {}", c.each_of(objects))
        })]
    }

    /// "For each opponent, choose a nonland permanent that player controls. Destroy one of them
    /// chosen at random." An indestructible permanent is never the one picked, by the card's
    /// ruling, which its text does not say.
    pub(in crate::render) fn one_chosen_destroyed_at_random(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choice(choice @ ChoiceEffect::ChooseOneForEachPlayer { .. }),
            Effect::ChooseAtRandom(Objects::Matching(
                &Objects::Those,
                Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
            )),
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: Regeneration::Allowed,
            },
        ] = *effects
        else {
            return None;
        };
        Some(vec![
            self.choice(&choice),
            "destroy one of them chosen at random".to_owned(),
        ])
    }
}

/// Whether `objects` are cards in the ability controller's own hand, library or graveyard.
pub(super) fn own_cards(objects: Objects) -> bool {
    if let Objects::Matching(objects, _)
    | Objects::ExceptThose(objects)
    | Objects::ExceptThoseOf(objects, _) = objects
    {
        return own_cards(*objects);
    }
    matches!(
        objects,
        Objects::InZoneOf {
            zone: crate::Zone::Hand | crate::Zone::Library | crate::Zone::Graveyard,
            players: Players::You,
            ..
        } | Objects::DrawnThisTurn(Players::You)
            | Objects::CardsIn {
                players: Players::You,
                ..
            }
    )
}

/// The part of `filter` that says the card type, which names one of what it accepts.
pub(super) fn typed(filter: crate::Filter) -> Option<crate::Filter> {
    match filter {
        crate::Filter::Types(_) => Some(filter),
        crate::Filter::All(parts) => parts.iter().find_map(|&part| typed(part)),
        _ => None,
    }
}
