// Generated from the card store by `just card header`: notes go below the end marker.
//! Compass Gnome {2}
//! Artifact Creature — Gnome, 2/1
//!
//! When this creature enters, you may search your library for a basic land card or Cave card,
//! reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 9ef40691633d, rulings, ui): `just set debt` says what is left to settle.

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
