// Generated from the card store by `just card header`: notes go below the end marker.
//! Odylic Wraith {3}{B}
//! Creature — Wraith, 2/2
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! Whenever this creature deals damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft ff1ead52d9b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OdylicWraith
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&discard(that_player(), 1))
    ])
    .card();
