// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostage Taker {2}{U}{B}
//! Creature — Human Pirate, 2/3
//!
//! When this creature enters, exile another target creature or artifact until this creature leaves
//! the battlefield. You may cast that card for as long as it remains exiled, and mana of any type
//! can be spent to cast that spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostageTaker
    .abilities(&[when_enters(&sequence(&[
        exile_until_this_leaves(target()),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.any_mana(),
        ),
    ]))
    .target(
        &TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
        )
        .other(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAKER: &str = Card::HostageTaker;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the taken creature may be cast with mana of any type")
            .hand(P0, &[TAKER])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(TAKER),
                Resolve,
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.controls(BEARS, 0),
            ]),
        Scenario::new("test-single-hostagetaker-castfromexile")
            .titled("Hostage Taker's controller can cast the modal double-faced card it exiled")
            .interaction(&["Akoum Warrior"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                    "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Island", "Island",
                    "Island", "Swamp",
                ],
            )
            .hand(P0, &["Akoum Warrior", "Hostage Taker"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Mountain", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, "Akoum Warrior"),
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Akoum Warrior",
                    count: 1,
                }),
                Action::cast(P0, "Hostage Taker"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Akoum Warrior"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Akoum Warrior"),
                    count: 0,
                }),
                Action::cast(P0, "Akoum Warrior"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Akoum Warrior",
                    count: 1,
                }),
            ]),
    ];
}
