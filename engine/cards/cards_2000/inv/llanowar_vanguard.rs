// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Vanguard {2}{G}
//! Creature — Dryad, 1/1
//!
//! {T}: This creature gets +0/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 4fa27fdca591, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarVanguard
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 4)],
        Duration::EndOfTurn,
    ))])
    .card();
