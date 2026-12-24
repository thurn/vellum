// Generated from the card store by `just card header`: notes go below the end marker.
//! Armaggon, Future Shark {6}{B}{B}
//! Legendary Creature — Shark Horror Mutant, 9/6
//!
//! Flash
//! When Armaggon enters, destroy up to three target creatures.
// End of the generated card header.
// Phase draft 4462ffee679e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmaggonFutureShark
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&destroy(target()))])
    .card();
