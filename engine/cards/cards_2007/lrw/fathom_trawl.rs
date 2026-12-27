// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Trawl {3}{U}{U}
//! Sorcery
//!
//! Reveal cards from the top of your library until you reveal three nonland cards. Put the nonland
//! cards revealed this way into your hand, then put the rest of the revealed cards on the bottom of
//! your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FathomTrawl
    .abilities(&[Ability::spell().effect(&reveal_until_then(
        you(),
        nonland(),
        &Revealed {
            found: PutTo::Hand { reveal: false },
            rest: LibraryRest::Bottom(LibraryOrder::Any),
            matches: 3,
        },
    ))])
    .card();
