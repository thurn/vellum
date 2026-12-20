// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Replica {3}
//! Artifact Creature — Zombie, 3/1
//!
//! {2}{B}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 194306497426: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
