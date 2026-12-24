// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa's Bargain {2/B}{2/G}{2/U}
//! Instant
//!
//! Look at the top four cards of your library. Put two of them into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasasBargain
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
    .card();
