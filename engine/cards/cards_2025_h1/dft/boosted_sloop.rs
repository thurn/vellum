// Generated from the card store by `just card header`: notes go below the end marker.
//! Boosted Sloop {1}{U}{R}
//! Artifact — Vehicle, 3/3
//!
//! Menace
//! Whenever you attack, draw a card, then discard a card.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 92e29a4a29ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoostedSloop
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::crew(1),
    ])
    .card();
