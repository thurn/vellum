// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidden Alchemy {2}{U}
//! Instant
//!
//! Look at the top four cards of your library. Put one of them into your hand and the rest into
//! your graveyard.
//! Flashback {6}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread cb5358a497ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForbiddenAlchemy
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        4,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{B}"),
        parts: &[],
    }])
    .card();
