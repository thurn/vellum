// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Thrush {2}
//! Creature — Bird, 1/2
//!
//! Flying
//! When this creature enters, you gain 2 life. You may search your library for a basic land card,
//! reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread ef4db78c92db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OldThrush
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 2),
        may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealOnTopAfterShuffle,
            ),
        ),
    ]))])
    .card();
