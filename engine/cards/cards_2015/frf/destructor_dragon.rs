// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructor Dragon {4}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature dies, destroy target noncreature permanent.
// End of the generated card header.
// Provisional (unread 457e866eeb80, rulings, ui): `just set debt` says what is left to settle.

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
