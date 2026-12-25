// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Hazard {R}
//! Sorcery
//!
//! Tectonic Hazard deals 1 damage to each opponent and each creature they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicHazard
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_opponent(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .card();
