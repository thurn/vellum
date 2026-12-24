// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshpulper Giant {5}{R}{R}
//! Creature — Giant, 4/4
//!
//! When this creature enters, you may destroy target creature with toughness 2 or less.
// End of the generated card header.
// Provisional (unread bbe87ca50bf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshpulperGiant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
