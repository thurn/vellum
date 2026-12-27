// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Plowbeast {4}{W}{U}
//! Artifact Creature — Beast, 3/6
//!
//! Defender
//! Plainscycling {2}, islandcycling {2} ({2}, Discard this card: Search your library for a Plains
//! or Island card, reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumPlowbeast
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();
