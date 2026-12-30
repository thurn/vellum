//! Neighbours of an instruction to create tokens: the player who creates them, how many,
//! whether they enter attacking, for X/X tokens their size, and the counters put on them after.

use vellum_card::{Arrival, Attacking, Effect, Players};

use super::super::super::Kind;
use super::super::super::operands::{amounts, objects_of, player_count, players};
use super::super::super::{here, leak, leak_slice};

#[allow(
    clippy::too_many_lines,
    reason = "one arm per token instruction variant"
)]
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
        Effect::CreateTokensTogether(player, kinds) => together(player, kinds, add),
        Effect::CreateTokensOfEach {
            player,
            tokens,
            count,
        } => of_each(player, tokens, count, add),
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
        Effect::CreateTokensWithCounters(made) => {
            player_count(
                made.player,
                made.count,
                |player, count| {
                    Effect::CreateTokensWithCounters(leak(vellum_card::CounteredTokens {
                        player,
                        count,
                        ..*made
                    }))
                },
                add,
            );
            for (name, counters) in amounts(made.counters) {
                let made = leak(vellum_card::CounteredTokens { counters, ..*made });
                let name = format!("counters {name}");
                add(Kind::Amount, name, Effect::CreateTokensWithCounters(made));
            }
        }
        Effect::CreateTokensBlocking(made) => {
            player_count(
                made.player,
                made.count,
                |player, count| {
                    Effect::CreateTokensBlocking(vellum_card::BlockingTokens {
                        player,
                        count,
                        ..made
                    })
                },
                add,
            );
            let idle = vellum_card::effect::build::create_tokens_arriving(
                made.player,
                made.token,
                made.count,
                Arrival::NONE,
            );
            add(Kind::EffectObjects, "blocking nothing".to_owned(), idle);
        }
        Effect::CreateTokensAttachedToPlayer {
            controller,
            token,
            amount,
            attached_to,
        } => {
            player_count(
                controller,
                amount,
                |controller, amount| Effect::CreateTokensAttachedToPlayer {
                    controller,
                    token,
                    amount,
                    attached_to,
                },
                add,
            );
        }
        _ => {}
    }
}

/// Changes the creator or the number of one kind in a grouped token instruction.
fn together(
    player: vellum_card::Players,
    kinds: &'static [(&'static vellum_card::CardDef, u8)],
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in players(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::CreateTokensTogether(player, kinds),
        );
    }
    for (index, &(token, count)) in kinds.iter().enumerate() {
        for (name, amount) in amounts(vellum_card::Amount::Fixed(count)) {
            let vellum_card::Amount::Fixed(amount) = amount else {
                continue;
            };
            let mut kinds = kinds.to_vec();
            kinds[index].1 = amount;
            let name = format!("{} {name}", token.name);
            add(
                Kind::Amount,
                name,
                Effect::CreateTokensTogether(player, leak_slice(kinds)),
            );
        }
    }
}

/// Other recipients, another count, and each kind left out of "[count] tokens of each".
fn of_each(
    player: vellum_card::Players,
    tokens: &'static [&'static vellum_card::CardDef],
    count: vellum_card::Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let make = |player, tokens, count| Effect::CreateTokensOfEach {
        player,
        tokens,
        count,
    };
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, make(player, tokens, count));
    }
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, make(player, tokens, count));
    }
    for (index, token) in tokens.iter().enumerate() {
        let mut fewer = tokens.to_vec();
        fewer.remove(index);
        let name = format!("no {}", token.name);
        add(Kind::Amount, name, make(player, leak_slice(fewer), count));
    }
}

/// "Attached to that creature" ([`Arrival::attached_to`]) left out of the copies an instruction
/// creates.
pub(super) fn unattached(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::CreateCopies {
        player,
        of,
        count,
        except,
        arrival,
    } = effect
    else {
        return;
    };
    if arrival.attached_to.is_none() {
        return;
    }
    let arrival = leak(Arrival {
        attached_to: None,
        ..*arrival
    });
    add(
        Kind::EffectObjects,
        "attached to nothing".to_owned(),
        Effect::CreateCopies {
            player,
            of,
            count,
            except,
            arrival,
        },
    );
}

/// The neighbours of an instruction that creates copies.
pub(super) fn copies(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::CreateCopies {
            player,
            of,
            count,
            except,
            arrival,
        } => {
            let copies = |of, count| Effect::CreateCopies {
                player,
                of,
                count,
                except,
                arrival,
            };
            for (name, count) in super::super::operands::amounts_matching(count, &|n| {
                super::super::accepted(copies(of, n))
            }) {
                add(Kind::Amount, name, copies(of, count));
            }
            objects_of(of, |of| copies(of, count), add);
            unattached(effect, add);
            // "Attacking that opponent" may not be a planeswalker of theirs.
            if arrival.attacking == Some(Attacking::ThatPlayer) {
                add(
                    Kind::EffectPlayers,
                    "attacking that player or their planeswalker".to_owned(),
                    Effect::CreateCopies {
                        player,
                        of,
                        count,
                        except,
                        arrival: const { &Arrival::attacking(Players::ThatPlayer) },
                    },
                );
            }
        }
        _ => unreachable!("an instruction that creates copies"),
    }
}
