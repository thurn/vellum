// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Plunder {4}{U}
//! Sorcery
//!
//! Look at the top X cards of your library, where X is three plus the number of creatures in your
//! party. Put three of those cards into your hand and the rest on the bottom of your library in a
//! random order. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyclavePlunder
    .abilities(&[Ability::spell().where_x().effect(&dig_looking(
        you(),
        Amount::Plus(3, &Amount::Party(Players::You)),
        taken_into_hand(3),
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
