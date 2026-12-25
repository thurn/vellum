// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Tanuki {4}{G}{G}
//! Enchantment Creature — Dog, 6/5
//!
//! Trample
//! Channel — {2}{G}, Discard this card: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 221b23acdcad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterTanuki
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::channel(mana("{2}{G}")).effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
