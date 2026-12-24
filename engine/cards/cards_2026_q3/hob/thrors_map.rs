// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrór's Map {2}
//! Legendary Artifact
//!
//! When Thrór's Map enters, search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread a4c62662b439, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrorsMap
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
