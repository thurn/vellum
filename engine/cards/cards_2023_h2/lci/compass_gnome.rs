// Generated from the card store by `just card header`: notes go below the end marker.
//! Compass Gnome {2}
//! Artifact Creature — Gnome, 2/1
//!
//! When this creature enters, you may search your library for a basic land card or Cave card,
//! reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Phase draft 9ef40691633d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompassGnome
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Cave),
            ]),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
