// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Blades {W}
//! Instant
//!
//! Rain of Blades deals 1 damage to each attacking creature.
// End of the generated card header.
// Provisional (unread 59c06a4575e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfBlades
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
