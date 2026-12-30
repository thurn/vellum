//! The words of instructions about the cards of a library or hand: "mill three cards", "surveil 2".

use super::super::Ctx;
use crate::effect::{Amount, Effect, Objects, Players, Taken};
use crate::filter::Filter;
use crate::trigger::{Dealing, DealtTo, TriggerEvent};

impl Ctx {
    /// The clauses of an instruction about the cards of a library or hand.
    #[allow(clippy::too_many_lines)] // A line or two per instruction.
    pub(super) fn library_clauses(&mut self, effect: &Effect) -> Vec<String> {
        match *effect {
            Effect::Search {
                player,
                filter,
                count,
                found,
            } => self.search(player, filter, count, found),
            Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
                either,
            } => self.search_zones(searcher, *owner, zones, filter, count, found, either),
            Effect::Wish { filter } => self.wish(filter),
            // "Shuffle Green Sun's Zenith into its owner's library": the owner is named last.
            Effect::ShuffleInto {
                player: Players::OwnerOf(owned),
                cards,
            } if owned == cards => self.shuffle_into_owners(cards),
            // "Shuffle all nonland cards from your graveyard into your library."
            Effect::ShuffleInto {
                player,
                cards:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        players,
                        filter,
                    },
            } if filter != Filter::Any && *players == player => {
                let whose = self.possessive(player);
                self.shuffled_this_way = Some(format!(
                    "the number of cards shuffled into {whose} library this way"
                ));
                vec![self.clause(player, ("shuffle", "shuffles"), |c| {
                    let kind = super::super::filters::Kind::Card(None);
                    let cards = c.noun(filter, kind).plural(kind);
                    format!("all {cards} from {whose} graveyard into {whose} library")
                })]
            }
            Effect::ShuffleInto { player, cards } => {
                vec![self.clause(player, ("shuffle", "shuffles"), |c| {
                    let cards =
                        c.objects(cards)
                            .replacen(" in your graveyard", " from your graveyard", 1);
                    format!("{cards} into {} library", c.possessive(player))
                })]
            }
            Effect::ShuffleTogether { players, cards } => self.shuffle_together(players, cards),
            Effect::ExileUntil {
                player,
                matching,
                when_found,
            } => self.exile_until_clauses(player, matching, when_found),
            Effect::Discover {
                player,
                value,
                then,
            } => self.discover(player, value, then),
            Effect::RevealUntil {
                player,
                filter,
                then: None,
            } => vec![self.reveal_until(player, filter, 1)],
            Effect::RevealUntil {
                player,
                filter,
                then: Some(then),
            } => self.reveal_until_then(player, filter, *then, None),
            Effect::RevealUntilCounted {
                player,
                filter,
                count,
                then,
            } => self.reveal_until_then(player, filter, *then, Some(count)),
            Effect::Dig {
                player,
                library,
                look,
                take: Taken::FaceDown(n),
                rest,
                ..
            } => self.dig_face_down(player, library, look, n, rest),
            Effect::Dig {
                player,
                library,
                look,
                take,
                top,
                top_optional,
                rest,
            } => self.dig(player, library, look, take, top, top_optional, rest),
            // "Fateseal 2" (CR 701.29a).
            Effect::Fateseal {
                player,
                library: Players::EachOpponent,
                count,
            } => vec![self.clause(player, ("fateseal", "fateseals"), |c| c.number_or_x(count))],
            Effect::Fateseal {
                player,
                library,
                count,
            } => self.fateseal(player, library, count),
            Effect::LookAt { player, cards } => vec![self.look_at_clause(player, cards)],
            // "Target opponent reveals their hand", as Fertile Imagination says.
            Effect::Reveal(Objects::InZoneOf {
                zone: crate::ids::Zone::Hand,
                players,
                filter: crate::Filter::Any,
            }) => vec![self.clause(*players, ("reveal", "reveals"), |c| {
                format!("{} hand", c.possessive(*players))
            })],
            Effect::Reveal(Objects::LibraryTop {
                players: Players::EachPlayer,
                count: Amount::Fixed(1),
            }) => vec!["each player reveals the top card of their library".to_owned()],
            Effect::Reveal(objects) => {
                self.revealed_yours |= matches!(
                    objects,
                    Objects::LibraryTop {
                        players: Players::You,
                        ..
                    }
                );
                vec![self.acts(("reveal", "reveals"), objects, "")]
            }
            Effect::ManifestDread(player) => {
                vec![
                    self.clause(player, ("manifest dread", "manifests dread"), |_| {
                        String::new()
                    }),
                ]
            }
            Effect::Manifest(manifest) => vec![self.turned_face_down(manifest)],
            Effect::Mill {
                player,
                count:
                    Amount::Half {
                        of:
                            &Amount::Count(&Objects::InZoneOf {
                                zone: crate::Zone::Library,
                                players,
                                filter: Filter::Any,
                            }),
                        round_up,
                    },
            } if *players == player => {
                let direction = if round_up { "up" } else { "down" };
                // The subject names a target first, so the library is "their".
                let whose = if player == Players::You {
                    "your"
                } else {
                    "their"
                };
                vec![self.clause(player, ("mill", "mills"), |_| {
                    format!("half {whose} library, rounded {direction}")
                })]
            }
            Effect::Mill { player, count } => {
                // Once the trigger named the damaged player, the mill says who puts cards away.
                self.state_you |= player == Players::You
                    && self.trigger.is_some_and(|trigger| {
                        matches!(
                            trigger.event,
                            TriggerEvent::DealsDamage {
                                dealing: Dealing::Combat,
                                to: DealtTo::Player,
                                ..
                            }
                        )
                    });
                let clause = self.cards(player, ("mill", "mills"), count);
                self.note_milled(player);
                self.lost_this_way = None;
                self.destroyed_this_way = None;
                vec![clause]
            }
            Effect::Scry { player, count } => {
                vec![self.clause(player, ("scry", "scries"), |c| c.number_or_x(count))]
            }
            Effect::Surveil { player, count } => {
                self.done_this_way = Some("put into your graveyard");
                let clause = self.clause(player, ("surveil", "surveils"), |c| c.number_or_x(count));
                // "Surveil 2, then draw a card." has no room for the reminder.
                let reminds = !self.then_follows();
                vec![match (player, count) {
                    _ if !reminds => clause,
                    (Players::You, Amount::Fixed(1)) => format!(
                        "{clause}. (Look at the top card of your library. You may put it into your graveyard.)"
                    ),
                    (Players::You, Amount::Fixed(n @ 2..)) => format!(
                        "{clause}. (Look at the top {} cards of your library, then put any number of \
                         them into your graveyard and the rest on top of your library in any order.)",
                        super::super::words::number(n)
                    ),
                    _ => clause,
                }]
            }
            _ => unreachable!("`effect_clauses` sends no other instruction here"),
        }
    }
}
