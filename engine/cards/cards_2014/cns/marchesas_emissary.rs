// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa's Emissary {3}{U}
//! Creature — Human Rogue, 2/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 46acade13b1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchesasEmissary
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::DETHRONE])
    .card();
