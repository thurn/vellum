// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Truth {1}{U}
//! Instant
//!
//! Look at the top three cards of your library. Put one of those cards into your hand, one into
//! your graveyard, and one on the bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_GRAVEYARD: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Graveyard,
    different: None,
};

pub static CARD: CardDef = Printed::MomentOfTruth
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        3,
        Taken::ChooseThen(&Choose::into_hand(1), &TO_GRAVEYARD),
        LibraryOrder::Any,
    ))])
    .card();
