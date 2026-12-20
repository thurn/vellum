// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Ravager {2}{R}
//! Creature — Elemental, 0/4
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft e6c73acd53bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenRavager
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
