//! Neighbours of instructions that give a player counters or offer a payment of counters or
//! mana.

use vellum_card::{Cost, Effect, ManaCost};

use super::super::super::Kind;
use super::super::super::costs::{parts, unsigned};
use super::super::super::operands::{chooser, player_count, player_counters as counter_kinds};

pub(super) fn player_counters(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::AddPlayerCounters {
            player,
            kind,
            count,
        } => {
            player_count(
                player,
                count,
                |player, count| Effect::AddPlayerCounters {
                    player,
                    kind,
                    count,
                },
                add,
            );
            for (name, kind) in counter_kinds(kind) {
                add(
                    Kind::PlacedCounter,
                    name,
                    Effect::AddPlayerCounters {
                        player,
                        kind,
                        count,
                    },
                );
            }
        }
        Effect::MayPayAnyCounters { player, kind } => {
            for (name, player) in chooser(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::MayPayAnyCounters { player, kind },
                );
            }
        }
        Effect::MayPay { player, cost } => {
            for (name, player) in chooser(player) {
                add(Kind::EffectPlayers, name, Effect::MayPay { player, cost });
            }
            if cost.parts().is_empty() {
                for generic in unsigned(cost.mana.generic) {
                    let mana = ManaCost {
                        generic,
                        ..cost.mana
                    };
                    add(
                        Kind::Amount,
                        format!("generic {generic}"),
                        Effect::MayPay {
                            player,
                            cost: Cost::mana(mana),
                        },
                    );
                }
            }
            // Life and counters: one more or one fewer of each part, or the part dropped.
            for (name, parts) in parts(cost.parts()) {
                add(
                    Kind::Amount,
                    name,
                    Effect::MayPay {
                        player,
                        cost: Cost::of(cost.mana, parts),
                    },
                );
            }
        }
        _ => unreachable!("only instructions about counters on players or optional payments"),
    }
}
