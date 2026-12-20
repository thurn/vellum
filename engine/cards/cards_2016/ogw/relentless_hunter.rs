// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Hunter {1}{R}{G}
//! Creature — Human Warrior, 3/3
//!
//! {1}{R}{G}: This creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Phase draft b51e6c3ea2df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessHunter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
