// Generated from the card store by `just card header`: notes go below the end marker.
//! Valakut Fireboar {4}{R}
//! Creature — Elemental Boar, 1/7
//!
//! Whenever this creature attacks, switch its power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 3d04946b8836, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValakutFireboar
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::SwitchPt],
        Duration::EndOfTurn,
    ))])
    .card();
