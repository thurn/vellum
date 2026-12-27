// Generated from the card store by `just card header`: notes go below the end marker.
//! Stomping Slabs {2}{R}
//! Sorcery
//!
//! Reveal the top seven cards of your library, then put those cards on the bottom of your library
//! in any order. If a card named Stomping Slabs was revealed this way, Stomping Slabs deals 7
//! damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StompingSlabs
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            reveal(top_of_library(&Players::You, 7)),
            if_then(
                exists(&Objects::Matching(
                    &those(),
                    Filter::Named(Card::StompingSlabs),
                )),
                &deal_damage_to_any_target(7),
            ),
            put_into_library(
                top_of_library(&Players::You, 7),
                LibraryPosition::BottomAnyOrder,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLABS: &str = Card::StompingSlabs;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Stomping Slabs deals 7 damage when it reveals another Stomping Slabs")
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[SLABS])
            .library(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    SLABS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SLABS),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(SLABS),
                THEM.life(13),
                ME.library_top(&[Card::Island]),
            ]),
        Scenario::new("Stomping Slabs deals no damage when it reveals no other Stomping Slabs")
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[SLABS])
            .library(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SLABS),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.library_top(&[Card::Island]),
            ]),
    ];
}
