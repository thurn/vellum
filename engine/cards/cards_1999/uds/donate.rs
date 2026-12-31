// Generated from the card store by `just card header`: notes go below the end marker.
//! Donate {2}{U}
//! Sorcery
//!
//! Target player gains control of target permanent you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Donate
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::permanent(Filter::Whose(&Players::You)),
        ])
        .effect(&modify(
            nth_target(1),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a donated Valgavoth changes what it exiles after Legerdemain")
                .interaction(&[
                    Card::ValgavothTerrorEater,
                    Card::VolcanicIsland,
                    Card::EliteVanguard,
                    Card::GoblinPiker,
                    Card::Legerdemain,
                    Card::Pyroclasm,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::ValgavothTerrorEater,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                        Card::GoblinPiker,
                    ],
                )
                .hand(P0, &[Card::Donate, Card::Pyroclasm, Card::Legerdemain])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::EliteVanguard])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Donate),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::choose(P0, DecisionKind::Target, Card::ValgavothTerrorEater),
                    Action::cast(P0, Card::Legerdemain),
                    Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                    Action::choose(P0, DecisionKind::Target, Card::GoblinPiker),
                    Action::cast(P0, Card::Pyroclasm),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: None,
                        count: 3,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
