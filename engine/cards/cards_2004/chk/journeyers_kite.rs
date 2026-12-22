// Generated from the card store by `just card header`: notes go below the end marker.
//! Journeyer's Kite {2}
//! Artifact
//!
//! {3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft 36a1dae78ee5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JourneyersKite
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();
