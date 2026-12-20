// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Hateblade {W}
//! Creature — Human Warrior, 1/1
//!
//! {B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy it.)
// End of the generated card header.
// Phase draft fa65cd07d18c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduHateblade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
