// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurer's Airship {3}
//! Artifact — Vehicle, 3/2
//!
//! Flying
//! Whenever this Vehicle attacks, draw a card, then discard a card.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread e51be3a1bd11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurersAirship
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::crew(2),
    ])
    .card();
