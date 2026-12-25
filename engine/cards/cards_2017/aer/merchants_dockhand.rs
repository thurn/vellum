// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant's Dockhand {1}
//! Artifact Creature — Construct, 1/2
//!
//! {3}{U}, {T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put
//! one of them into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 168ad87cb98a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantsDockhand
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{U}"),
        &[
            CostPart::TAP,
            CostPart::tap_x(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        ],
    ))
    .effect(&dig_looking(
        you(),
        Amount::X,
        taken_into_hand(1),
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .card();
