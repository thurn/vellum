// Generated from the card store by `just card header`: notes go below the end marker.
//! Kwain, Itinerant Meddler {W}{U}
//! Legendary Creature — Rabbit Wizard, 1/3
//!
//! {T}: Each player may draw a card, then each player who drew a card this way gains 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KwainItinerantMeddler
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw_then_gain(each_player(), 1, 1, 0))])
    .card();
