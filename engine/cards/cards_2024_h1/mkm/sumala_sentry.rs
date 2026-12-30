// Generated from the card store by `just card header`: notes go below the end marker.
//! Sumala Sentry {G}{W}
//! Creature — Elf Archer, 1/3
//!
//! Reach
//! Whenever a face-down permanent you control is turned face up, put a +1/+1 counter on it and a
//! +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a face-down permanent you control is turned face up": only a face-down permanent
/// can be turned face up.
const YOUR_PERMANENT_TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    Subject::A(Filter::Whose(&Players::You)),
);

pub static CARD: CardDef = Printed::SumalaSentry
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&YOUR_PERMANENT_TURNED_UP).effect(&add_counters_to_both(
            Objects::TriggeredOn,
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENTRY: &str = Card::SumalaSentry;
    const BEARS: &str = Prop::GreenCreature;
    const INVISIBLE_WOMAN: &str = Card::InvisibleWomanSueStorm;
    const LEYLINE: &str = Card::LeylineOfTransformation;
    const SCALES: &str = Card::HardenedScales;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "A manifested creature turned face up gets a counter, and so does Sumala Sentry",
        )
        .permanents(P0, &[Permanent::new(BEARS).manifested()])
        .battlefield(P0, &[SENTRY, Card::Forest, Card::Forest])
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.counters(SENTRY, CounterKind::PlusOne, 1),
        ]),
        // Leyline of Transformation makes both creatures Heroes, so Invisible Woman's "whenever
        // you put one or more +1/+1 counters on one or more other Heroes you control" is about
        // both counters, and it triggers once because they are put on at the same time.
        Scenario::new("Sumala Sentry puts both of its counters on in one event")
            .interaction(&[LEYLINE, INVISIBLE_WOMAN])
            .permanents(P0, &[Permanent::new(BEARS).manifested()])
            .battlefield(
                P0,
                &[
                    SENTRY,
                    INVISIBLE_WOMAN,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[LEYLINE])
            .actions(&[
                ME.casts(LEYLINE),
                Resolve,
                ME.chooses_named("Hero"),
                Action::TurnFaceUp {
                    player: P0,
                    card: BEARS,
                },
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                ME.counters(SENTRY, CounterKind::PlusOne, 1),
                stack(1),
                Resolve,
                ME.yes(),
                stack(0),
            ]),
        // "It" and "this creature" are the same permanent, which is given two counters at once.
        // Hardened Scales makes those three, where two placements of one would become four.
        Scenario::new("Sumala Sentry turned face up itself gets both of its counters at once")
            .interaction(&[SCALES])
            .permanents(P0, &[Permanent::new(SENTRY).manifested()])
            .battlefield(P0, &[SCALES, Card::Forest, Card::Plains])
            .actions(&[
                Action::TurnFaceUp {
                    player: P0,
                    card: SENTRY,
                },
                Resolve,
                ME.counters(SENTRY, CounterKind::PlusOne, 3),
            ]),
    ];
}
