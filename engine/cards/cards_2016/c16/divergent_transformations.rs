// Generated from the card store by `just card header`: notes go below the end marker.
//! Divergent Transformations {6}{R}
//! Instant
//!
//! Undaunted (This spell costs {1} less to cast for each opponent.)
//! Exile two target creatures. For each of those creatures, its controller reveals cards from the
//! top of their library until they reveal a creature card, puts that card onto the battlefield,
//! then shuffles the rest into their library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivergentTransformations
    .abilities(&[
        Ability::undaunted(),
        Ability::spell()
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile(target()),
                for_each_object(
                    those(),
                    &reveal_until_then(
                        controller_of(Objects::Each),
                        creature(),
                        &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIVERGENT: &str = Card::DivergentTransformations;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::Flier;
    const FOUND: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Two opponents make it cost {4}{R}.
        Scenario::new("Divergent Transformations replaces a creature of each of two players")
            .seats(3)
            .battlefield(
                P0,
                &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MINE],
            )
            .hand(P0, &[DIVERGENT])
            .library(P0, &[ISLAND, FOUND])
            .battlefield(P1, &[THEIRS])
            .library(P1, &[ISLAND, FOUND])
            .actions(&[
                ME.casts(DIVERGENT),
                ME.targets(MINE),
                Resolve,
                ME.has(Zone::Exile, MINE, 1),
                THEM.has(Zone::Exile, THEIRS, 1),
                ME.controls(FOUND, 1),
                THEM.controls(FOUND, 1),
            ]),
    ];
}
