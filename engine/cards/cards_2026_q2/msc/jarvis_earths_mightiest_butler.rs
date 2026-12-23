// Generated from the card store by `just card header`: notes go below the end marker.
//! Jarvis, Earth's Mightiest Butler {2}{U}
//! Legendary Creature — Human Advisor, 1/4
//!
//! Whenever you cast a Hero spell, draw a card.
// End of the generated card header.
// Phase draft 25ab40b01afc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JarvisEarthsMightiestButler
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Hero),
    ))
    .effect(&draw(you(), 1))])
    .card();
