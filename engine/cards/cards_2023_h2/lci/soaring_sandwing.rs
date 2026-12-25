// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Sandwing {4}{W}{W}
//! Creature — Dinosaur, 3/5
//!
//! Flying
//! When this creature enters, you gain 3 life.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 9c8ba5c9fa80, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringSandwing
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
