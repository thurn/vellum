// Generated from the card store by `just card header`: notes go below the end marker.
//! Moopsy {G}
//! Creature — Beast, 1/1
//!
//! Deathtouch
//! {2}: This creature gains reach until end of turn.
// End of the generated card header.
// Phase draft 6efaca0a4d9b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moopsy
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
