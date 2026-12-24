// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightstalker Engine {4}{B}
//! Creature — Nightstalker, */3
//!
//! Nightstalker Engine's power is equal to the number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread 5991770209e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightstalkerEngine
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )))],
    })])
    .card();
