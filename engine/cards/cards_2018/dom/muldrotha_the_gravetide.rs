// Generated from the card store by `just card header`: notes go below the end marker.
//! Muldrotha, the Gravetide {3}{B}{G}{U}
//! Legendary Creature — Elemental Avatar, 6/6
//!
//! During each of your turns, you may play a land and cast a permanent spell of each permanent type
//! from your graveyard. (If a card has multiple permanent types, choose one as you play it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuldrothaTheGravetide
    .abilities(&[Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE])
    .card();
