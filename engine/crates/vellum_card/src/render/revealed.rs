//! A revealed top card put into its player's hand, and a choice of who loses life equal to its
//! mana value, as Caustic Bronco says. A sequence with no such choice is `revealed_then`'s.

use super::Ctx;
use crate::effect::{Amount, Effect, Objects, Players};

impl Ctx {
    /// The clauses of a sequence in which several players each reveal the top card of their
    /// library, each lose life equal to the mana value of the card another of them revealed, and
    /// each put their own card into their hand, or `None` for any other sequence.
    pub(super) fn revealed_by_each(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Reveal(Objects::LibraryTop {
                players: revealing @ Players::Target(_),
                count: Amount::Fixed(1),
            }),
            Effect::ForEachPlayer {
                players: losing,
                starting_with_you: false,
                effect:
                    Effect::LoseLife {
                        player: Players::ThatPlayer,
                        amount:
                            Amount::ManaValue(
                                card @ Objects::RevealedBy(Players::EachOther(Players::ThatPlayer)),
                            ),
                    },
            },
            Effect::ReturnToHand(Objects::RevealedBy(returning)),
        ] = effects
        else {
            return None;
        };
        if losing != *revealing || returning != revealing {
            return None;
        }
        let who = self.player(**revealing);
        let card = self.objects(*card);
        Some(vec![
            format!("{who} each reveal the top card of their library"),
            format!("they each lose life equal to the mana value of {card}"),
            "then they each put the card they revealed into their hand".to_owned(),
        ])
    }

    /// The clauses of a sequence that reveals the top card of your library, puts it into your
    /// hand, and then has one player or another lose life equal to its mana value, or `None` for
    /// any other sequence.
    pub(super) fn revealed_to_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Reveal(Objects::LibraryTop {
                players: Players::You,
                count: Amount::Fixed(1),
            }),
            Effect::ReturnToHand(Objects::Those),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        let mut clauses = Vec::new();
        match rest {
            // "You lose life equal to that card's mana value if this creature isn't saddled.
            // Otherwise, each opponent loses that much life."
            [
                Effect::If {
                    condition,
                    then:
                        Effect::LoseLife {
                            player: first,
                            amount: amount @ Amount::ManaValue(Objects::Those),
                        },
                    otherwise:
                        Some(Effect::LoseLife {
                            player: second,
                            amount: other,
                        }),
                },
            ] if amount == other => {
                let condition = self.condition(*condition);
                clauses.push(
                    "reveal the top card of your library and put it into your hand".to_owned(),
                );
                let who = self.player(*first);
                let verb = if *first == Players::You {
                    "lose"
                } else {
                    "loses"
                };
                clauses.push(format!(
                    "{who} {verb} life equal to that card's mana value if {condition}"
                ));
                let otherwise =
                    self.clause(*second, ("lose", "loses"), |_| "that much life".to_owned());
                clauses.push(format!("otherwise, {otherwise}"));
            }
            _ => return None,
        }
        Some(clauses)
    }
}

/// The card `players` revealed ([`crate::Objects::RevealedBy`]):
/// "the card revealed by the other player", and "the card they revealed".
pub(super) const fn by(players: Players) -> &'static str {
    if matches!(players, Players::EachOther(_)) {
        "the card revealed by the other player"
    } else if matches!(players, Players::You) {
        "the card you revealed"
    } else {
        "the card they revealed"
    }
}

impl Ctx {
    /// [`Objects::DrawnThisTurn`]: "the cards in your hand drawn this turn".
    pub(super) fn drawn_this_turn(&mut self, players: Players) -> String {
        let whose = self.possessive(players);
        format!("the cards in {whose} hand drawn this turn")
    }

    /// [`Effect::ExchangeLife`]: "exchange life totals with target opponent".
    pub(super) fn life_exchange(&mut self, with: Players) -> String {
        self.clause(Players::You, ("exchange", "exchanges"), |c| {
            format!("life totals with {}", c.player(with))
        })
    }
}
