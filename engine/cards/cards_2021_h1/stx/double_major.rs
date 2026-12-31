// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Major {G}{U}
//! Instant
//!
//! Copy target creature spell you control, except it isn't legendary if the spell is legendary. (A
//! copy of a creature spell becomes a token.)
// End of the generated card header.

use crate::prelude::*;

/// Nonlegendary is part of the copy's copiable values. [CR 707.9b] says “The final set of
/// values for that characteristic becomes part of the copiable values of the copy.”
///
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
pub static CARD: CardDef = Printed::DoubleMajor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, creature_you_control()))
        .effect(&copy_spell_except_keeping_targets(
            target(),
            ExceptIx::new(0),
        ))])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOUBLE_MAJOR: &str = Card::DoubleMajor;
    const CAELORNA: &str = Card::CaelornaCoralTyrant;

    pub const SCENARIOS: &[Scenario] = &[
        // The copy of a legendary creature spell isn't legendary, so the legend rule keeps the
        // token and the card. Reki sees only the one cast: the copy is not cast. Reki is cast
        // first, so it is not on the battlefield when the scenario starts.
        Scenario::new("Double Major's copy of a legendary creature spell is not legendary")
            .interaction(&[Card::RekiTheHistoryOfKamigawa])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(
                P0,
                &[Card::RekiTheHistoryOfKamigawa, CAELORNA, DOUBLE_MAJOR],
            )
            .library(P0, &[Card::Plains; 3])
            .actions(&[
                ME.casts(Card::RekiTheHistoryOfKamigawa),
                Resolve,
                ME.casts(CAELORNA),
                ME.casts(DOUBLE_MAJOR),
                Resolve,
                Resolve,
                ME.token_pt(CAELORNA, 0, 8),
                ME.controls(CAELORNA, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
                Resolve,
                ME.controls(CAELORNA, 2),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("test-copy-asspell")
            .titled(
                "Double Major copies a modal double-faced creature spell into a second creature",
            )
            .interaction(&["Akoum Warrior"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                    "Island", "Forest",
                ],
            )
            .hand(P0, &["Akoum Warrior", "Double Major"])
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
                Action::cast(P0, "Double Major"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Stack { count: 2 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Stack { count: 2 }),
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
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Akoum Warrior",
                    count: 2,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
            ]),
    ];
}
