// Generated from the card store by `just card header`: notes go below the end marker.
//! Bala Ged Scorpion {3}{B}
//! Creature — Scorpion, 2/3
//!
//! When this creature enters, you may destroy target creature with power 1 or less.
// End of the generated card header.
// Phase draft 682bba507b50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalaGedScorpion
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(1)]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
