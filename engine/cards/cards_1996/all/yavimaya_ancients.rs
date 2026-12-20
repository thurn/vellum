// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Ancients {3}{G}{G}
//! Creature — Treefolk, 2/7
//!
//! {G}: This creature gets +1/-2 until end of turn.
// End of the generated card header.
// Phase draft aff00d6a1536: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaAncients
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -2)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
