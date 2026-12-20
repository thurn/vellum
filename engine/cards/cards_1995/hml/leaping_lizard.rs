// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaping Lizard {1}{G}{G}
//! Creature — Lizard, 2/3
//!
//! {1}{G}: This creature gets -0/-1 and gains flying until end of turn.
// End of the generated card header.
// Phase draft e630f9932d9b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeapingLizard
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(0, -1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
