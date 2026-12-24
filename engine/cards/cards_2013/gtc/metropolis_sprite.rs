// Generated from the card store by `just card header`: notes go below the end marker.
//! Metropolis Sprite {1}{U}
//! Creature — Faerie Rogue, 1/2
//!
//! Flying
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread b45202d0b2ec, rulings, ui): `just set debt` says what is left to settle.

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
