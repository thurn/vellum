// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructor Dragon {4}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature dies, destroy target noncreature permanent.
// End of the generated card header.
// Phase draft 457e866eeb80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructorDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&destroy(target()))])
    .card();
