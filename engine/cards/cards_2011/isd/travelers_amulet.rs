// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveler's Amulet {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Phase draft d2b596537b94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelersAmulet
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();
