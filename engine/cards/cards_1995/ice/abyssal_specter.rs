// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Specter {2}{B}{B}
//! Creature — Specter, 2/3
//!
//! Flying
//! Whenever this creature deals damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft 3a59c305321e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&discard(that_player(), 1))
    ])
    .card();
