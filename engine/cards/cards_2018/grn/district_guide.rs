// Generated from the card store by `just card header`: notes go below the end marker.
//! District Guide {2}{G}
//! Creature — Elf Scout, 2/2
//!
//! When this creature enters, you may search your library for a basic land card or Gate card,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft ec23752bda86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistrictGuide
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Gate),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
