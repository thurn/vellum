// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Warrior {1}{G}
//! Creature — Insect Warrior, 2/2
//!
//! {5}{G}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 55945ac2fc06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraulWarrior
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
