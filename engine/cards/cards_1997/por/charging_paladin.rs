// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Paladin {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, it gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft a96fda6e9ab4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingPaladin
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
