// Generated from the card store by `just card header`: notes go below the end marker.
//! Standstill {1}{U}
//! Enchantment
//!
//! When a player casts a spell, sacrifice this enchantment. If you do, each of that player's
//! opponents draws three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Standstill
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any)).effect(&sequence(&[
            sacrifice(this()),
            if_then(
                Condition::Did,
                &draw(
                    Players::EachOther(&Players::ControllerOf(Objects::TriggeredOn)),
                    3,
                ),
            ),
        ])),
    ])
    .card();
