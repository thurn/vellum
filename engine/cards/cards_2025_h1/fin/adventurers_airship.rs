// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurer's Airship {3}
//! Artifact — Vehicle, 3/2
//!
//! Flying
//! Whenever this Vehicle attacks, draw a card, then discard a card.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft e51be3a1bd11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurersAirship
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::crew(2),
    ])
    .card();
