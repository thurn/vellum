// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm {G}
//! Instant
//!
//! Sandstorm deals 1 damage to each attacking creature.
// End of the generated card header.
// Provisional (unread 453ca696dd50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sandstorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
