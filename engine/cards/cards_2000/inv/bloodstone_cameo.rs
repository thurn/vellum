// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodstone Cameo {3}
//! Artifact
//!
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Phase draft ea18f938c31f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodstoneCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_1100,
        amount: 1,
    })])
    .card();
