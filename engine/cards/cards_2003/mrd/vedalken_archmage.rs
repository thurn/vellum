// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Archmage {2}{U}{U}
//! Creature — Vedalken Wizard, 0/2
//!
//! Whenever you cast an artifact spell, draw a card.
// End of the generated card header.
// Provisional (unread 237e7531fb08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenArchmage
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&draw(you(), 1))])
    .card();
