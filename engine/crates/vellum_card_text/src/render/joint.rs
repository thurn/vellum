//! The words of a choice several players make before anything happens
//! ([`JointChoice`]).

mod seated;

use super::Ctx;
use super::filters::Kind;
use super::words;
use crate::effect::{Effect, JointChoice, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::prompt::Place;
pub(super) use seated::side;

impl Ctx {
    pub(super) fn joint(&mut self, choice: &JointChoice) -> String {
        match *choice {
            JointChoice::OfferEach {
                players,
                action,
                per_acceptance,
            } => {
                let who = self.player(players);
                let action_words = as_each(&self.effect(action));
                let reward = self.effect(per_acceptance).join(" and ");
                let did = if matches!(action, Effect::Search { .. }) {
                    "searches a library this way"
                } else {
                    "does"
                };
                format!("{who} may {action_words}. For each opponent who {did}, {reward}")
            }
            JointChoice::CollectEach {
                first,
                among,
                controllers_may: false,
                ..
            } => {
                let what = match *among {
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        filter,
                        ..
                    } => {
                        let kind = Kind::Card(None);
                        let card = self.noun(filter, kind).indefinite(kind);
                        format!("{card} in their graveyard")
                    }
                    Objects::All { filter, .. } => {
                        let kind = Kind::Permanent;
                        self.noun(filter, kind).indefinite(kind)
                    }
                    other => self.objects(other),
                };
                self.plural = true;
                if first == Players::EachOpponent {
                    format!(
                        "starting with the next opponent in turn order, each player chooses {what}"
                    )
                } else if first == Players::You {
                    format!("starting with you, each player chooses {what}")
                } else {
                    format!("each player chooses {what}")
                }
            }
            JointChoice::CollectEach { among, prompt, .. } => {
                let verb = if prompt.places[0] == Place::Exile {
                    "exile"
                } else {
                    "choose"
                };
                let chosen = self.objects(*among);
                format!(
                    "for each opponent, choose {chosen}. For each permanent chosen this way, its \
                     controller may {verb} it"
                )
            }
            JointChoice::DrawThenGain {
                max,
                drawn: 0,
                short,
                ..
            } => {
                let most = words::number(max);
                format!(
                    "each player may draw up to {most} cards. For each card less than {most} a \
                     player draws this way, that player gains {short} life"
                )
            }
            JointChoice::DrawThenGain { max, drawn, .. } => {
                let cards = if max == 1 {
                    "a card".to_owned()
                } else {
                    format!("up to {} cards", words::number(max))
                };
                format!(
                    "each player may draw {cards}, then each player who drew a card this way \
                     gains {drawn} life"
                )
            }
            JointChoice::DrawThenOffer { players, then } => self.drawn_this_way_text(players, then),
            JointChoice::KeepColorByController => "each player chooses a color. Then exile each \
                 permanent unless it's colorless or it's only the color its controller chose"
                .to_owned(),
            JointChoice::TapOneForEach {
                players,
                among,
                then,
            } => self.tapped_for_each_text(players, among, then),
            JointChoice::DistinctPlayers(effects) => self.distinct_players(effects),
            JointChoice::NoStrongerThanYours(among) => self.no_stronger(among),
            JointChoice::OwnThenOwn { first, then, among } => self.own_then_own(first, then, among),
            JointChoice::CountersOnChosen {
                players,
                among,
                own: true,
                kind,
                count,
                ..
            } => self.clause(players, ("put", "puts"), |c| {
                c.counters_on_chosen(among, kind, count)
            }),
            JointChoice::CountersOnChosen {
                players,
                among,
                own: false,
                kind,
                count,
                ..
            } => self.chooses_for_counters(players, among, kind, count),
            JointChoice::BalanceDiscardingFirst => {
                super::choices::balanced("players discard cards and sacrifice creatures")
            }
            JointChoice::ShuffleSearchers => {
                "then each player who searched a library this way shuffles".to_owned()
            }
        }
    }

    /// "Draw a card, then each other player may draw a card. Whenever a card is drawn this way, ..."
    /// ([`JointChoice::DrawThenOffer`]).
    fn drawn_this_way_text(&mut self, players: Players, then: AbilityIx) -> String {
        let who = self.player(players);
        let reflexive = self.reflexive(None, then).join(". ");
        let does = (reflexive.strip_prefix("when you do")).unwrap_or(&reflexive);
        // A target chosen among several opponents says so, since nobody chooses it.
        let does = does.replace(
            "target opponent chosen at random",
            "target opponent chosen at random from among your opponents",
        );
        format!("draw a card, then {who} may draw a card. Whenever a card is drawn this way{does}")
    }

    /// "For each opponent, tap up to one untapped creature you control. When you do, ..."
    /// ([`JointChoice::TapOneForEach`]).
    fn tapped_for_each_text(&mut self, players: Players, among: Filter, then: AbilityIx) -> String {
        let who = if players == Players::EachOpponent {
            "opponent"
        } else {
            "player"
        };
        let kind = Kind::Permanent;
        let tapped = self.noun(among, kind).singular(kind);
        self.tapped_for_each = true;
        let reflexive = self.reflexive(None, then).join(". ");
        self.tapped_for_each = false;
        let reflexive = words::capitalized(&reflexive);
        format!("for each {who}, tap up to one untapped {tapped}. {reflexive}")
    }
}

/// What "that player" does, said as what each of them may do: "draw a card and create a token".
pub(super) fn as_each(clauses: &[String]) -> String {
    let said: Vec<String> = (clauses.iter())
        .map(|clause| {
            let clause = clause.strip_prefix("that player ").unwrap_or(clause);
            let (verb, rest) = clause.split_once(' ').unwrap_or((clause, ""));
            let base = match verb {
                "draws" => "draw",
                "creates" => "create",
                "searches" => "search",
                other => other,
            };
            format!("{base} {rest}")
        })
        .collect();
    said.join(" and ").replace(" and puts ", " and put ")
}
