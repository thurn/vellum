// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Entity {8}
//! Artifact Creature — Elemental, 7/7
//!
//! Flying
//! When this creature enters, if you cast it, destroy all nonartifact creatures.
// End of the generated card header.
// Phase draft 9b7cd9776bc9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineEntity
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ]))))])
    .card();
