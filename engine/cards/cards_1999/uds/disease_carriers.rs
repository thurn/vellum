// Generated from the card store by `just card header`: notes go below the end marker.
//! Disease Carriers {2}{B}{B}
//! Creature — Rat, 2/2
//!
//! When this creature dies, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft 0ddddf09e55e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiseaseCarriers
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
