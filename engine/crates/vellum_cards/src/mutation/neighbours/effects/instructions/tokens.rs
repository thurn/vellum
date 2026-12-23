//! Neighbours of an instruction to create tokens: the player who creates them, how many,
//! whether they enter attacking, and for X/X tokens their size.

use vellum_card::{Arrival, Attacking, Effect};

use super::super::super::Kind;
use super::super::super::operands::{amounts, player_count};
use super::super::super::{here, leak};

pub(super) fn neighbours(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::CreateTokens {
            player,
            token,
            count,
            arrival,
        } => {
            player_count(
                player,
                count,
                |player, count| Effect::CreateTokens {
                    player,
                    token,
                    count,
                    arrival,
                },
                add,
            );
            // In a two-player game "each opponent", "that player" and "the defending player"
            // are the same one player to attack, so the other word for who is attacked would be
            // a mutant no scenario tells from the card. Tokens that attack no one are not.
            if let Some(Attacking::Players(defenders)) = arrival.attacking {
                let peaceful = Arrival {
                    attacking: None,
                    ..arrival
                };
                let found = vec![("attacking no one".to_owned(), peaceful)];
                for (name, arrival) in here("Players", defenders.players(), found) {
                    add(
                        Kind::EffectPlayers,
                        name,
                        Effect::CreateTokens {
                            player,
                            token,
                            count,
                            arrival,
                        },
                    );
                }
            }
        }
        Effect::CreateSizedTokens(sized) => {
            player_count(
                sized.player,
                sized.count,
                |player, count| {
                    Effect::CreateSizedTokens(leak(vellum_card::SizedTokens {
                        player,
                        count,
                        ..*sized
                    }))
                },
                add,
            );
            for (name, size) in amounts(sized.size) {
                let sized = leak(vellum_card::SizedTokens { size, ..*sized });
                add(Kind::Amount, name, Effect::CreateSizedTokens(sized));
            }
        }
        _ => {}
    }
}
