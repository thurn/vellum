// Generated from the card store by `just card header`: notes go below the end marker.
//! Malboro {4}{B}{B}
//! Creature — Plant Horror, 4/4
//!
//! Bad Breath — When this creature enters, each opponent discards a card, loses 2 life, and exiles
//! the top three cards of their library.
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Malboro
    .abilities(&[
        when_enters(&sequence(&[
            discard(each_opponent(), 1),
            lose_life(each_opponent(), 2),
            exile(top_of_library(&each_opponent(), 3)),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bad Breath")])
    .card();
