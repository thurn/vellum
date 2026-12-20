// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Vanguard {2}{G}
//! Creature — Dryad, 1/1
//!
//! {T}: This creature gets +0/+4 until end of turn.
// End of the generated card header.
// Phase draft 4fa27fdca591: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarVanguard
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 4)],
        Duration::EndOfTurn,
    ))])
    .card();
