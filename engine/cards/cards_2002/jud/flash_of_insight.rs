// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash of Insight {X}{1}{U}
//! Instant
//!
//! Look at the top X cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
//! Flashback—{1}{U}, Exile X blue cards from your graveyard. (You may cast this card from your
//! graveyard for its flashback cost, then exile it. You can't exile Flash of Insight to pay for its
//! own flashback cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashOfInsight
    .abilities(&[Ability::spell().effect(&dig_looking(
        you(),
        Amount::X,
        taken_into_hand(1),
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[CostPart::exile_x_from_graveyard(Filter::Colors(
            Colors::BLUE,
        ))],
    }])
    .card();
