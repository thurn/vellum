// Generated from the card store by `just card header`: notes go below the end marker.
//! Jumbo Cactuar {5}{G}{G}
//! Creature — Plant, 1/7
//!
//! 10,000 Needles — Whenever this creature attacks, it gets +9999/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JumboCactuar
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPtLarge(9999, 0)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "10,000 Needles")])
    .card();
