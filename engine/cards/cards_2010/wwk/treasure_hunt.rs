// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Hunt {1}{U}
//! Sorcery
//!
//! Reveal cards from the top of your library until you reveal a nonland card, then put all cards
//! revealed this way into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasureHunt
    .abilities(&[Ability::spell().effect(&reveal_until_then(
        you(),
        nonland(),
        &Revealed {
            found: PutTo::Hand { reveal: false },
            rest: LibraryRest::Hand,
            matches: 1,
        },
    ))])
    .card();
