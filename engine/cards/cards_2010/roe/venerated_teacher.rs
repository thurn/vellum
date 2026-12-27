// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerated Teacher {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, put two level counters on each creature you control with level up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeneratedTeacher
    .abilities(&[when_enters(&add_counters(
        permanents(Filter::All(&[
            creature(),
            Filter::Whose(&Players::You),
            with_level_up(),
        ])),
        CounterKind::Level,
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEACHER: &str = Card::VeneratedTeacher;
    const STUDENT: &str = Card::StudentOfWarfare;

    const BASE: Scenario = Scenario::setup()
        .interaction(&[STUDENT])
        .hand(P0, &[TEACHER])
        .battlefield(P0, &[STUDENT, Card::Island, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled(
            "a leveler with no counters reaches level 2 at once, and no other creature does",
        )
        .battlefield(
            P0,
            &[
                STUDENT,
                Prop::Vanilla,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[STUDENT])
        .actions(&[
            ME.casts(TEACHER),
            Resolve,
            Resolve,
            ME.counters(STUDENT, CounterKind::Level, 2),
            ME.pt(STUDENT, 3, 3),
            ME.counters(Prop::Vanilla, CounterKind::Level, 0),
            ME.counters(TEACHER, CounterKind::Level, 0),
            THEM.counters(STUDENT, CounterKind::Level, 0),
        ]),
        BASE.titled("a leveler that has lost its abilities gets no counters")
            .interaction(&[STUDENT, Card::TurnToFrog])
            .hand(P0, &[TEACHER, Card::TurnToFrog])
            .battlefield(
                P0,
                &[
                    STUDENT,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Card::TurnToFrog),
                Resolve,
                ME.casts(TEACHER),
                Resolve,
                Resolve,
                ME.counters(STUDENT, CounterKind::Level, 0),
            ]),
        BASE.titled("a copy of a leveler gets two level counters")
            .interaction(&[STUDENT, Card::Clone])
            .hand(P0, &[TEACHER, Card::Clone])
            .battlefield(P0, &[Card::Island; 7])
            .battlefield(P1, &[STUDENT])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(STUDENT),
                ME.casts(TEACHER),
                Resolve,
                Resolve,
                ME.counters(STUDENT, CounterKind::Level, 2),
                ME.pt(STUDENT, 3, 3),
                THEM.counters(STUDENT, CounterKind::Level, 0),
            ]),
    ];
}
