// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Spirit {4}{U}
//! Creature — Elemental Spirit, 2/3
//!
//! {U}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft df5e6d19c673: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaSpirit
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
