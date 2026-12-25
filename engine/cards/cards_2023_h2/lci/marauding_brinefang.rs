// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Brinefang {5}{U}{U}
//! Creature — Dinosaur, 6/7
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread dab6bf3737be, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingBrinefang
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
        Ability::ward(Cost::mana(mana("{3}"))),
    ])
    .card();
