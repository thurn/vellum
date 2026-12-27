// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Parting {3}{B}{B}
//! Sorcery
//!
//! Search your library for two cards. Put one into your hand and the other into your graveyard.
//! Then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalParting
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Any,
        count: Amount::Fixed(2),
        found: Found::Split {
            first: PutTo::Hand { reveal: false },
            rest: PutTo::Graveyard,
        },
    })])
    .card();
