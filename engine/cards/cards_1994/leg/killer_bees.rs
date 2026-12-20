// Generated from the card store by `just card header`: notes go below the end marker.
//! Killer Bees {1}{G}{G}
//! Creature — Insect, 0/1
//!
//! Flying
//! {G}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft ac3b17978ce2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillerBees
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
