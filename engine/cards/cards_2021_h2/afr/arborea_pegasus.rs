// Generated from the card store by `just card header`: notes go below the end marker.
//! Arborea Pegasus {3}{W}
//! Creature — Pegasus, 2/3
//!
//! Flying
//! When this creature enters, target creature gets +1/+1 and gains flying until end of turn.
// End of the generated card header.
// Phase draft b5eab298e24c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArboreaPegasus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
