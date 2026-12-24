// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhessian Zombies {4}{U}{B}
//! Creature — Zombie, 2/4
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Islandcycling {2}, swampcycling {2} ({2}, Discard this card: Search your library for an Island
//! or Swamp card, reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 32ae4b4d5b7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhessianZombies
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card();
