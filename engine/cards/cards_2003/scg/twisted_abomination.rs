// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Abomination {5}{B}
//! Creature — Zombie Mutant, 5/3
//!
//! {B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 38c35a987ebb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedAbomination
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card();
