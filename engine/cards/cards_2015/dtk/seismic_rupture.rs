// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Rupture {2}{R}
//! Sorcery
//!
//! Seismic Rupture deals 2 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread d6c3bee92c48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicRupture
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
