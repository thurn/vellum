// Generated from the card store by `just card header`: notes go below the end marker.
//! Balamb T-Rexaur {4}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Trample
//! When this creature enters, you gain 3 life.
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalambTRexaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
    ])
    .card();
