// Generated from the card store by `just card header`: notes go below the end marker.
//! Machinate {1}{U}{U}
//! Instant
//!
//! Look at the top X cards of your library, where X is the number of artifacts you control. Put one
//! of those cards into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 940ceb52adff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Machinate
    .abilities(&[Ability::spell().where_x().effect(&dig_looking(
        you(),
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        taken_into_hand(1),
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .card();
