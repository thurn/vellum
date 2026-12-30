// Generated from the card store by `just card header`: notes go below the end marker.
//! Chiss-Goria, Forge Tyrant {6}{R}{R}{R}
//! Legendary Creature — Dragon, 5/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying, haste
//! Whenever Chiss-Goria attacks, exile the top five cards of your library. You may cast an artifact
//! spell from among them this turn. If you do, it has affinity for artifacts.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChissGoriaForgeTyrant
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        whenever_attacks(&sequence(&[
            exile(top_of_library(&Players::You, 5)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN
                    .spells(&Filter::Types(Types::ARTIFACT))
                    .once()
                    .with_affinity(&AFFINITY_FOR_ARTIFACTS),
            ),
        ])),
    ])
    .card();
