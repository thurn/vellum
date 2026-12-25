// Generated from the card store by `just card header`: notes go below the end marker.
//! Sensei's Divining Top {1}
//! Artifact
//!
//! {1}: Look at the top three cards of your library, then put them back in any order.
//! {T}: Draw a card, then put this artifact on top of its owner's library.
// End of the generated card header.
// Provisional (unread 469845b0a2e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenseisDiviningTop
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&reorder_top(you(), 3)),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            draw(you(), 1),
            put_into_library(this(), LibraryPosition::Top),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
