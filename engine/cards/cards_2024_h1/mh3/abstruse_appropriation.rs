// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstruse Appropriation {2}{W}{B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Exile target nonland permanent. You may cast that card for as long as it remains exiled, and you
//! may spend colorless mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbstruseAppropriation
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.colorless_any_color(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Abstruse Appropriation lets colorless mana pay a gold creature's color")
                .interaction(&[Card::DarkheartSliver])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::AbstruseAppropriation, Card::Wastes])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::DarkheartSliver])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::AbstruseAppropriation),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Exile,
                        card: Card::DarkheartSliver,
                        available: false,
                    }),
                    Action::PlayLand {
                        player: P0,
                        card: Card::Wastes,
                    },
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Exile,
                        card: Card::DarkheartSliver,
                        available: true,
                    }),
                    Action::activate(P0, Card::Swamp, 0),
                    Action::cast(P0, Card::DarkheartSliver),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::DarkheartSliver,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Wastes,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Wastes,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Plains,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Plains,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Swamp,
                        count: 4,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Swamp,
                        count: 0,
                    }),
                ]),
        ];
}
