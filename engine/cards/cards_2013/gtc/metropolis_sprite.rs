// Generated from the card store by `just card header`: notes go below the end marker.
//! Metropolis Sprite {1}{U}
//! Creature — Faerie Rogue, 1/2
//!
//! Flying
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft b45202d0b2ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetropolisSprite
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
