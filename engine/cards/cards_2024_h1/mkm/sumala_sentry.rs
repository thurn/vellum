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
        Ability::triggered(&YOUR_PERMANENT_TURNED_UP).effect(&sequence(&[
            add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENTRY: &str = Card::SumalaSentry;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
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
    ])];
}
