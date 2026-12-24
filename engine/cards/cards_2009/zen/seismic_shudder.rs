// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Shudder {1}{R}
//! Instant
//!
//! Seismic Shudder deals 1 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 0fc77d77bce2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicShudder
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
