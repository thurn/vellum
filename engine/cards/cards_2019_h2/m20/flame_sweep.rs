// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Sweep {2}{R}
//! Instant
//!
//! Flame Sweep deals 2 damage to each creature except for creatures you control with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameSweep
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::All(&[yours(), Filter::Keywords(Keywords::FLYING)])),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
