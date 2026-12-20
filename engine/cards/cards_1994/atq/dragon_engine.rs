// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Engine {3}
//! Artifact Creature — Dragon Construct, 1/3
//!
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft f2d66a26d298: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonEngine
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
