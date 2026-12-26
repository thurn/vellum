//! What an effect that has a player choose objects says: "choose a creature you control",
//! "search your library for a card", "choose an artifact and a creature ..., then sacrifice
//! the rest".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{list, types as type_words, with_article};
use crate::characteristics::Types;
use crate::effect::{Effect, Objects, PickLimit, Players};
use crate::filter::Filter;

/// What an effect whose controller makes every player's keep choices says.
pub(in crate::render) const YOU_CHOOSE: &str = "you choose the permanents for each player";

impl Ctx {
    pub(super) fn keep_by_power(&mut self, players: Players, among: Filter, limit: u8) -> String {
        self.clause(players, ("choose", "chooses"), |ctx| {
            let pool = ctx.noun(among, Kind::Permanent).plural(Kind::Permanent);
            let control = if players == Players::You { "you control" } else { "they control" };
            let sacrifice = ctx.verb("sacrifice", "sacrifices");
            format!("any number of {pool} {control} with total power {limit} or less, then {sacrifice} all other {pool} {control}")
        })
    }

    /// "Each opponent chooses an artifact and a creature from among the nonland permanents
    /// they control, then sacrifices the rest."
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
        let choose = self.clause(players, ("choose", "chooses"), |ctx| {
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
        });
        let sacrifice = if players == Players::You {
            "sacrifice"
        } else {
            "sacrifices"
        };
        format!("{choose}, then {sacrifice} the rest")
    }

    /// "Choose a creature you control", which later instructions name as "it".
    pub(super) fn choose(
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

    /// "Search your library and graveyard for five cards" (a pick for a search), or "choose two
    /// cards from among the cards in your hand", which later instructions name as "them".
    pub(super) fn choose_cards(
        &mut self,
        player: Players,
        among: Objects,
        count: crate::Amount,
        (limit, prompt): (PickLimit, crate::prompt::Prompt),
    ) -> Vec<String> {
        self.those_yours = own_cards(among);
        if let (PickLimit::OneOfEachInOrder, Objects::Matching(&from, Filter::AnyOf(kinds))) =
            (limit, among)
        {
            self.plural = true;
            return vec![self.clause(player, ("choose", "chooses"), |c| {
                let from = c.objects(from);
                format!("{} from among {from}", c.one_of_each_kind(kinds, "then"))
            })];
        }
        if limit.is_up_to() {
            self.plural = true;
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
                } else if count == crate::Amount::Fixed(u8::MAX) {
                    // "Any number of other nonland permanents".
                    let among = match named {
                        Objects::Other(_) => c.several(named, false),
                        _ => among.to_owned(),
                    };
                    format!("any number of {among}")
                } else if count == crate::Amount::TimesKicked {
                    // "Choose up to X creatures ..., where X is the number of times this
                    // spell was kicked".
                    let this = &c.this;
                    format!("up to X {among}, where X is the number of times {this} was kicked")
                } else if count == crate::Amount::CountersPaid {
                    // "Choose up to that many creatures tapped this way".
                    format!("up to that many {among}")
                } else {
                    let total = if let PickLimit::UpToTotal(stat, total) = limit {
                        format!(" with total {} {total} or less", stat.name())
                    } else {
                        String::new()
                    };
                    let count = c.count_of(count, "one", "");
                    format!("up to {count} from among {among}{total}")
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

    /// "Choose a creature card in your graveyard at random", which later instructions name as
    /// "it".
    pub(super) fn choose_at_random(&mut self, among: Objects) -> Vec<String> {
        let clause = self.clause(Players::You, ("choose", "chooses"), |c| {
            // "A card at random exiled with this enchantment": "at random" follows the noun.
            if among == Objects::ExiledWithThis {
                return format!("a card at random exiled with {}", c.this);
            }
            format!("{} at random", c.one_of(among))
        });
        self.plural = false;
        vec![clause]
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
            format!("a {which} counter on {}", c.each_of(objects))
        })]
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

impl Ctx {
    /// Each player chooses before the single exile instruction moves all chosen objects.
    pub(in crate::render) fn exile_from_hand_or_battlefield(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            first @ ..,
            Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among: Objects::And(hand, permanents),
                        optional: false,
                        hidden: false,
                        ..
                    },
            },
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if **hand != crate::effect::build::hand_of(&Players::ThatPlayer)
            || **permanents
                != crate::effect::build::permanents_controlled_by(
                    &Players::ThatPlayer,
                    crate::Filter::Any,
                )
        {
            return None;
        }
        let mut text = self.sequence(first);
        if let [draw] = text.as_mut_slice()
            && draw.starts_with("draw ")
        {
            draw.insert_str(0, "you ");
        }
        text.push(
            "each opponent exiles a card from their hand or a permanent they control".to_owned(),
        );
        Some(text)
    }
}
