// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Vandals {2}{R}
//! Creature — Human Rogue, 4/1
//!
//! Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Phase draft 66c06a0c563d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonVandals
    .abilities(&[
        Ability::echo(mana("{2}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
