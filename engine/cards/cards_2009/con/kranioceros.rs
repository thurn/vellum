// Generated from the card store by `just card header`: notes go below the end marker.
//! Kranioceros {4}{R}
//! Creature — Beast, 5/2
//!
//! {1}{W}: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft 069fee064ed8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kranioceros
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
