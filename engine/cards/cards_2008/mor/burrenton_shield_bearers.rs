// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrenton Shield-Bearers {4}{W}
//! Creature — Kithkin Soldier, 3/3
//!
//! Whenever this creature attacks, target creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft 694fc4de967b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrentonShieldBearers
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
