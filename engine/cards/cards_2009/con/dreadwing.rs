// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadwing {B}
//! Creature — Zombie, 1/1
//!
//! {1}{U}{R}: This creature gets +3/+0 and gains flying until end of turn.
// End of the generated card header.
// Phase draft 7c7aaffd8b6c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreadwing
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
