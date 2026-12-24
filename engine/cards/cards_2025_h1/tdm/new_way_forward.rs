// Generated from the card store by `just card header`: notes go below the end marker.
//! New Way Forward {2}{U}{R}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, prevent that damage.
//! When damage is prevented this way, New Way Forward deals that much damage to that source's
//! controller and you draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NewWayForward
    .abilities(&[
        Ability::spell().effect(&prevent_next_damage_then(&Filter::Any, 1)),
        // "When damage is prevented this way".
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Carried,
            },
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
        ])),
    ])
    .card();
