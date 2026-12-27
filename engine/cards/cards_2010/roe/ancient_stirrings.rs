// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Stirrings {G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a colorless card from among them and
//! put it into your hand. Then put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientStirrings
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Colorless)),
        LibraryOrder::Any,
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::StopThen])])
    .card();
