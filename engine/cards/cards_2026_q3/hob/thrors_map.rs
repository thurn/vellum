// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrór's Map {2}
//! Legendary Artifact
//!
//! When Thrór's Map enters, search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft a4c62662b439: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
