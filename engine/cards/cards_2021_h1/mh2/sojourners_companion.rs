// Generated from the card store by `just card header`: notes go below the end marker.
//! Sojourner's Companion {7}
//! Artifact Creature — Salamander, 4/4
//!
//! Affinity for artifacts
//! Artifact landcycling {2} ({2}, Discard this card: Search your library for an artifact land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SojournersCompanion
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
