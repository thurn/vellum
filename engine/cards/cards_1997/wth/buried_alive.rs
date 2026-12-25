// Generated from the card store by `just card header`: notes go below the end marker.
//! Buried Alive {2}{B}
//! Sorcery
//!
//! Search your library for up to three creature cards, put them into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuriedAlive
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(3),
        found: Found::IntoGraveyard,
    })])
    .card();
