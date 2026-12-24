// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Entity {8}
//! Artifact Creature — Elemental, 7/7
//!
//! Flying
//! When this creature enters, if you cast it, destroy all nonartifact creatures.
// End of the generated card header.
// Provisional (unread 9b7cd9776bc9, rulings, ui): `just set debt` says what is left to settle.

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
