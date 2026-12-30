// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellyn Harbreeze, Busybody {3}{W}
//! Legendary Creature — Human Peasant, 2/4
//!
//! {T}: Look at the top X cards of your library, where X is the number of tokens you created this
//! turn. Put one of those cards into your hand and the rest on the bottom of your library in a
//! random order.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of tokens you created this turn."
const X: Amount = Amount::Tally(Players::You, Tally::TokensCreated, Span::ThisTurn);

pub static CARD: CardDef = Printed::EllynHarbreezeBusybody
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .where_x()
            .effect(&dig_looking(
                you(),
                X,
                taken_into_hand(1),
                LibraryRest::Bottom(LibraryOrder::Random),
            )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
