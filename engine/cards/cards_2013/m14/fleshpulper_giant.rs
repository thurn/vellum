// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshpulper Giant {5}{R}{R}
//! Creature — Giant, 4/4
//!
//! When this creature enters, you may destroy target creature with toughness 2 or less.
// End of the generated card header.
// Phase draft bbe87ca50bf6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshpulperGiant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
