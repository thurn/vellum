// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Land Dinosaur {4}{G}{G}
//! Creature — Dinosaur, 7/6
//!
//! Trample
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 7b76eb49f4ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageLandDinosaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ])),
    )])
    .card();
