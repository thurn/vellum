// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Glaciers {2}{U}{U}
//! Creature — Elemental, 2/5
//!
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft f10d56f0cd79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfGlaciers
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
