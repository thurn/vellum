// Generated from the card store by `just card header`: notes go below the end marker.
//! Galloping Lizrog {3}{G}{U}
//! Creature — Frog Lizard, 3/3
//!
//! Trample
//! When this creature enters, you may remove any number of +1/+1 counters from among creatures you
//! control. If you do, put twice that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallopingLizrog
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
        Effect::Choice(ChoiceEffect::Counters(
            CounterChoice::RemoveAnyCountersAmong {
                among: permanents(Filter::All(&[creature(), yours()])),
                kind: CounterKind::PlusOne,
            },
        )),
        if_then(
            if_you_do(),
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Times(2, &Amount::ThatMany),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIZROG: &str = Card::GallopingLizrog;
    const GATOR: &str = Card::Scuttlegator;
    const HAND: &[&str] = &[LIZROG];
    const BOARD: &[Permanent] = &[
        Permanent::new(GATOR).counters(CounterKind::PlusOne, 2),
        Permanent::new(Card::Forest),
        Permanent::new(Card::Forest),
        Permanent::new(Card::Forest),
        Permanent::new(Card::Island),
        Permanent::new(Card::Island),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Galloping Lizrog doubles the counters it takes from another creature")
            .interaction(&[Card::Scuttlegator])
            .hand(P0, HAND)
            .permanents(P0, BOARD)
            .actions(&[
                ME.casts(LIZROG),
                Resolve,
                Resolve,
                ME.picks_up_to(GATOR),
                ME.picks_up_to(GATOR),
                ME.counters(GATOR, CounterKind::PlusOne, 0),
                ME.counters(LIZROG, CounterKind::PlusOne, 4),
            ]),
        Scenario::new("Galloping Lizrog may stop after one counter")
            .interaction(&[Card::Scuttlegator])
            .hand(P0, HAND)
            .permanents(P0, BOARD)
            .actions(&[
                ME.casts(LIZROG),
                Resolve,
                Resolve,
                ME.picks_up_to(GATOR),
                ME.done_picking(),
                ME.counters(GATOR, CounterKind::PlusOne, 1),
                ME.counters(LIZROG, CounterKind::PlusOne, 2),
            ]),
    ];
}
