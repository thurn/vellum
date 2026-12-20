// Generated from the card store by `just card header`: notes go below the end marker.
//! Devkarin Dissident {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! {4}{G}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 0d0a70712ab7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevkarinDissident
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
