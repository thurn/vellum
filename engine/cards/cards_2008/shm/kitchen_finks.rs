// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitchen Finks {1}{G/W}{G/W}
//! Creature — Ouphe, 3/2
//!
//! When this creature enters, you gain 2 life.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitchenFinks
    .abilities(&[when_enters(&gain_life(you(), 2)), Ability::persist()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Persist and lifelink both apply when Kitchen Finks dies blocking")
                .interaction(&["Wurmcoil Engine"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Kitchen Finks"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Wurmcoil Engine"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, "Wurmcoil Engine"),
                    Action::choose(P0, DecisionKind::Blocker, "Kitchen Finks"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Wurmcoil Engine",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Kitchen Finks",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Kitchen Finks",
                        token: false,
                        power: 2,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 22,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 26,
                    }),
                ]),
        ];
}
