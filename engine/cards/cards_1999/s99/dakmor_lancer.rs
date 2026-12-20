// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Lancer {4}{B}{B}
//! Creature — Human Knight, 3/3
//!
//! When this creature enters, destroy target nonblack creature.
// End of the generated card header.
// Phase draft c96dedddc391: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorLancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
