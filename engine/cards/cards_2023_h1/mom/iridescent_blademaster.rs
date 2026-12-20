// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Blademaster {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! {3}{G}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 006f195a2b9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridescentBlademaster
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
