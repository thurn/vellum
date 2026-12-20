// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Shrinekeeper {2}{U}{R}{W}
//! Creature — Dragon, 3/3
//!
//! Flying, haste
//! Whenever this creature deals combat damage to a player, you gain 1 life and draw a card.
// End of the generated card header.
// Phase draft be93068d767c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiShrinekeeper
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)])),
    ])
    .card();
