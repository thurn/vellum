// Generated from the card store by `just card header`: notes go below the end marker.
//! Rock Soldiers {3}{R}
//! Artifact Creature — Elemental Soldier, 4/3
//!
//! When this creature enters, destroy up to one target noncreature artifact.
// End of the generated card header.
// Provisional (unread 9f98bf2a8b6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockSoldiers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
