// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattered Thoughts {3}{U}
//! Instant
//!
//! Look at the top four cards of your library. Put two of those cards into your hand and the rest
//! into your graveyard.
// End of the generated card header.
// Provisional (unread db0cf0b832ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScatteredThoughts
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        4,
        &Choose {
            count: 2,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
