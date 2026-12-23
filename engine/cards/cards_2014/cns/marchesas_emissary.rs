// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa's Emissary {3}{U}
//! Creature — Human Rogue, 2/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 46acade13b1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchesasEmissary
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::DETHRONE])
    .card();
