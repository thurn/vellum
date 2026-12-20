// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Baboons {3}{R}
//! Creature — Monkey, 2/2
//!
//! When this creature enters, destroy target nonbasic land.
// End of the generated card header.
// Phase draft 19a7f864c9a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousBaboons
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
