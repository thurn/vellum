// Generated from the card store by `just card header`: notes go below the end marker.
//! Warpath {3}{R}
//! Instant
//!
//! Warpath deals 3 damage to each blocking creature and each blocked creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warpath
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::AnyOf(&[
            Filter::All(&[creature(), Filter::Blocking]),
            Filter::All(&[creature(), Filter::Blocked]),
        ]))),
        amount: Amount::Fixed(3),
    })])
    .card();
