// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Fracture {1}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller draws a card.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 41de87f292c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamFracture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            draw(controller_of(target()), 1),
            draw(you(), 1),
        ]))])
    .card();
