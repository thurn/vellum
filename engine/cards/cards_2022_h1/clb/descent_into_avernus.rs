// Generated from the card store by `just card header`: notes go below the end marker.
//! Descent into Avernus {2}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, put two descent counters on this enchantment. Then each player
//! creates X Treasure tokens and this enchantment deals X damage to each player, where X is the
//! number of descent counters on this enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "X is the number of descent counters on this enchantment."
const X: Amount = Amount::Counters(Objects::This, CounterKind::Descent);

pub static CARD: CardDef = Printed::DescentIntoAvernus
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Descent, 2),
            create_tokens_arriving(each_player(), &TREASURE, X, Arrival::NONE),
            Effect::DealDamage {
                to: Recipients::Players(each_player()),
                amount: X,
            },
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
