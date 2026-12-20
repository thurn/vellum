// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill to the Bone {3}{B}
//! Instant
//!
//! Destroy target nonsnow creature.
// End of the generated card header.
// Phase draft 516e038358b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillToTheBone
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::SNOW)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
