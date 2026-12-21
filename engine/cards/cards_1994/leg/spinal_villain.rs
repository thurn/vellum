// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Villain {2}{R}
//! Creature — Beast, 1/2
//!
//! {T}: Destroy target blue creature.
// End of the generated card header.
// Phase draft 59826967df51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalVillain
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
        ))
        .effect(&destroy(target()))])
    .card();
