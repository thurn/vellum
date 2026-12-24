// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophet of Distortion {U}
//! Creature — Eldrazi Drone, 1/2
//!
//! Devoid (This card has no color.)
//! {3}{C}: Draw a card. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread f597bedb607e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProphetOfDistortion
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{C}"))).effect(&draw(you(), 1))])
    .card();
