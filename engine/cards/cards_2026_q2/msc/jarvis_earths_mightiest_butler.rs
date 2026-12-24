// Generated from the card store by `just card header`: notes go below the end marker.
//! Jarvis, Earth's Mightiest Butler {2}{U}
//! Legendary Creature — Human Advisor, 1/4
//!
//! Whenever you cast a Hero spell, draw a card.
// End of the generated card header.
// Provisional (unread 25ab40b01afc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JarvisEarthsMightiestButler
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Hero),
    ))
    .effect(&draw(you(), 1))])
    .card();
