// Generated from the card store by `just card header`: notes go below the end marker.
//! Assembly-Worker {3}
//! Artifact Creature — Assembly-Worker, 2/2
//!
//! {T}: Target Assembly-Worker creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 001991b2bc54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssemblyWorker
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::AssemblyWorker),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
