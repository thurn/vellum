//! Templates for the choices that act on counters or move permanents and cards: counters
//! put or removed, permanents chosen by type, and cards revealed, shuffled and sacrificed.

use super::{
    Amount, Arrival, CounterKind, Ctx, ExceptIx, Filter, Kind, Objects, Players, Recipients, Types,
    Zone, ZoneSet, list, types, with_article,
};
use crate::effect::LinkedChoice;

impl Ctx {
    /// "You may remove any number of +1/+1 counters from among creatures you control".
    pub(in crate::render) fn counters_from_among(
        &mut self,
        among: Objects,
        kind: CounterKind,
    ) -> String {
        let among = self.several(among, false);
        self.plural = false;
        let kind = kind.name();
        format!("you may remove any number of {kind} counters from among {among}")
    }

    /// "Choose a counter on target permanent or player. Give that permanent or player another
    /// counter of that kind".
    pub(in crate::render) fn duplicate_counter_kind(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Both(Players::Target(player_spec), Objects::Target(obj_spec))
                if player_spec == obj_spec =>
            {
                let target = self.objects(Objects::Target(obj_spec));
                let kind = if target == "target permanent or player" {
                    "permanent or player"
                } else {
                    target.strip_prefix("target ").unwrap_or(target.as_str())
                };
                format!(
                    "choose a counter on {target}. Give that {kind} another counter of that kind"
                )
            }
            Recipients::Permanents(objects) => {
                let who = self.objects(objects);
                format!("choose a counter on {who}. Give it another counter of that kind")
            }
            Recipients::Players(players) => {
                let who = self.player(players);
                format!("choose a counter on {who}. Give that player another counter of that kind")
            }
            _ => "choose a counter on that permanent or player. Give that permanent or player another counter of that kind".to_owned(),
        }
    }

    /// "Choose a counter on target permanent or suspended card. Remove that counter from that
    /// permanent or card or put another of those counters on it."
    pub(in crate::render) fn add_or_remove_counter_kind(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Permanents(objects) => {
                let target = self.objects(objects);
                let noun = if target == "target permanent or suspended card" {
                    "permanent or card"
                } else {
                    target.strip_prefix("target ").unwrap_or(target.as_str())
                };
                format!(
                    "choose a counter on {target}. Remove that counter from that {noun} or put \
                     another of those counters on it"
                )
            }
            _ => "choose a counter on that permanent or card. Remove that counter from that \
                  permanent or card or put another of those counters on it"
                .to_owned(),
        }
    }

    /// "For each flip you won, create a token that's a copy of that creature."
    pub(in crate::render) fn copy_for_each_flip(
        &mut self,
        player: Players,
        of: Objects,
        except: Option<ExceptIx>,
        arrival: Arrival,
    ) -> Vec<String> {
        let (named, one) = (Some("that creature"), Amount::Fixed(1));
        let copy = self.copies_created(player, of, named, one, except, arrival);
        self.plural = true;
        vec![format!("for each flip you won, {copy}")]
    }

    /// "For each player, you choose from among the permanents that player controls an artifact
    /// and a creature. Then each player sacrifices all other nonland permanents they control."
    pub(in crate::render) fn choose_by_type(
        &mut self,
        players: Players,
        choose_from: Filter,
        among: Filter,
        categories: &[Types],
    ) -> String {
        let choices = categories
            .iter()
            .map(|&category| with_article(&list(&types(category), "or")))
            .collect::<Vec<_>>();
        let choices = list(&choices, "and");
        let kind = Kind::Permanent;
        let from = self.noun(choose_from, kind).plural(kind);
        let pool = self.noun(among, kind).plural(kind);
        let each = match players {
            Players::EachOpponent => "each opponent",
            _ => "each player",
        };
        format!(
            "for {each}, you choose from among the {from} that player controls {choices}. Then \
             {each} sacrifices all other {pool} they control"
        )
    }

    /// "Each opponent chooses two cards in their graveyard and exiles the rest"
    /// ([`ChoiceEffect::KeepInGraveyardExileRest`]).
    pub(in crate::render) fn keeps(&mut self, players: Players, keep: u8) -> String {
        let who = self.player(players);
        let cards = self.count_of(Amount::Fixed(keep), "card", "cards");
        format!("{who} chooses {cards} in their graveyard and exiles the rest")
    }

    /// "Exile a permanent you control or a card from your hand or graveyard"
    /// ([`ChoiceEffect::ExileOneOfOwn`]).
    pub(in crate::render) fn exiles_own(&mut self, player: Players, zones: ZoneSet) -> String {
        let who = self.player(player);
        let (verb, control, whose) = if player == Players::You {
            ("exile".to_owned(), "you control", "your")
        } else {
            (format!("{who} exiles"), "they control", "their")
        };
        let mut what = Vec::new();
        if zones.contains(Zone::Battlefield) {
            what.push(format!("a permanent {control}"));
        }
        let cards: Vec<String> = [(Zone::Hand, "hand"), (Zone::Graveyard, "graveyard")]
            .into_iter()
            .filter(|&(zone, _)| zones.contains(zone))
            .map(|(_, name)| name.to_owned())
            .collect();
        if !cards.is_empty() {
            what.push(format!("a card from {whose} {}", list(&cards, "or")));
        }
        format!("{verb} {}", list(&what, "or"))
    }

    /// "For each permanent destroyed this way, its controller reveals cards ..."
    /// ([`ChoiceEffect::RevealForDestroyed`]).
    pub(in crate::render) fn reveals_for_destroyed(&mut self, matching: Filter) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(matching, kind).singular(kind));
        format!(
            "for each permanent destroyed this way, its controller reveals cards from the top of \
             their library until {card} is revealed and exiles that card. Those players put the \
             exiled cards onto the battlefield, then shuffle"
        )
    }

    /// The wording of a [`ChoiceEffect::Linked`] choice.
    pub(in crate::render) fn linked(&mut self, linked: LinkedChoice) -> String {
        match linked {
            LinkedChoice::ShuffleThenRevealOne { shuffled, matching } => {
                self.shuffles_then_reveals_one(*shuffled, matching)
            }
            LinkedChoice::ExileByCardType { player, .. } => format!(
                "exile up to one card of each card type from {}'s graveyard",
                self.player(player)
            ),
        }
    }

    /// "Each player shuffles all creatures they own into their library ..."
    /// ([`LinkedChoice::ShuffleThenRevealOne`]).
    pub(in crate::render) fn shuffles_then_reveals_one(
        &mut self,
        shuffled: Filter,
        matching: Filter,
    ) -> String {
        let kind = Kind::Permanent;
        let mine = self.noun(shuffled, kind);
        let (all, one) = (mine.plural(kind), mine.singular(kind));
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(matching, kind).singular(kind));
        format!(
            "each player shuffles all {all} they own into their library. Each player who \
             shuffled a nontoken {one} into their library this way reveals cards from the top \
             of their library until they reveal {card}, then puts that card onto the \
             battlefield and the rest on the bottom of their library in a random order"
        )
    }

    /// "Each opponent sacrifices an artifact creature and a nonartifact creature of their
    /// choice" ([`ChoiceEffect::SacrificeByFilters`]).
    pub(in crate::render) fn sacrifices_by_filters(
        &mut self,
        players: Players,
        filters: &[Filter],
    ) -> String {
        self.sacrificers = Some(players);
        let verb = ("sacrifice", "sacrifices");
        self.clause(players, verb, |c| {
            let kind = Kind::Permanent;
            let each: Vec<String> = filters
                .iter()
                .map(|&filter| c.noun(filter, kind).indefinite(kind))
                .collect();
            let whose = if players == Players::You {
                "your"
            } else {
                "their"
            };
            format!("{} of {whose} choice", list(&each, "and"))
        })
    }
}
