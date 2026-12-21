// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Orangutan {2}{G}
//! Creature — Ape, 2/2
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Phase draft 69a6d0569f38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiOrangutan
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
