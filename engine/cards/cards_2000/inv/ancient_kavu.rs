// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Kavu {3}{R}
//! Creature — Kavu, 3/3
//!
//! {2}: This creature becomes colorless until end of turn.
// End of the generated card header.
// Phase draft 12b223fe3d0b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::SetColors(Colors::NONE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
