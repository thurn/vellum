// Generated from the card store by `just card header`: notes go below the end marker.
//! Raph & Mikey, Troublemakers {5}{R/G}{R/G}
//! Legendary Creature — Mutant Ninja Turtle, 7/7
//!
//! Trample, haste
//! Whenever Raph & Mikey attack, reveal cards from the top of your library until you reveal a
//! creature card. Put that card onto the battlefield tapped and attacking and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphMikeyTroublemakers
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[whenever_attacks(&reveal_until_then(
        you(),
        creature(),
        &Revealed {
            found: PutTo::BattlefieldAttacking,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
            matches: 1,
        },
    ))])
    .card();
