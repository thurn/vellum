// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Ripple {1}{U}
//! Instant
//!
//! Target artifact, creature, or land phases out. (While it's phased out, it's treated as though it
//! doesn't exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityRipple
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&phase_out(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature phased out before it connives still draws and discards")
                .interaction(&["Psychic Pickpocket", "Sol Ring"])
                .seed(0)
                .battlefield(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .hand(
                    P0,
                    &["Psychic Pickpocket", "Reality Ripple", "Grizzly Bears"],
                )
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Sol Ring"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Psychic Pickpocket"),
                    Resolve,
                    Action::cast(P0, "Reality Ripple"),
                    Action::choose(P0, DecisionKind::Target, "Psychic Pickpocket"),
                    Action::choose(P0, DecisionKind::ChooseObject, "Grizzly Bears"),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Grizzly Bears"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Sol Ring"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Psychic Pickpocket",
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Psychic Pickpocket",
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                ]),
        ];
}
