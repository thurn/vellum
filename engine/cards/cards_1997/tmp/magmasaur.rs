// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmasaur {3}{R}{R}
//! Creature — Elemental Dinosaur, 0/0
//!
//! This creature enters with five +1/+1 counters on it.
//! At the beginning of your upkeep, you may remove a +1/+1 counter from this creature. If you
//! don't, sacrifice this creature and it deals damage equal to the number of +1/+1 counters on it
//! to each creature without flying and each player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHERWISE: Effect = sequence(&[
    sacrifice(this()),
    Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
    },
]);

pub static CARD: CardDef = Printed::Magmasaur
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
            if_then(Condition::Not(&Condition::Did), &OTHERWISE),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGMASAUR: &str = Card::Magmasaur;
    const LANDS: &[&str] = &[Card::Island; 5];
    const UNSUMMON: &str = Card::Unsummon;
    const ANTHEM: &str = Card::GloriousAnthem;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A sacrificed Magmasaur deals damage equal to the counters it had")
            .interaction(&[ANTHEM])
            .battlefield(P0, &[ANTHEM])
            .permanents(
                P0,
                &[Permanent::new(MAGMASAUR).counters(CounterKind::PlusOne, 3)],
            )
            .library(P0, LANDS)
            .library(P1, LANDS)
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, MAGMASAUR, 1),
                ME.life(17),
                THEM.life(17),
            ]),
        // It deals the damage though it can no longer be sacrificed, with the counters it last
        // had (see CR 608.2h).
        Scenario::new("A Magmasaur returned in response still deals its damage")
            .interaction(&[UNSUMMON])
            .permanents(
                P0,
                &[Permanent::new(MAGMASAUR).counters(CounterKind::PlusOne, 3)],
            )
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[UNSUMMON])
            .library(P0, LANDS)
            .library(P1, LANDS)
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(UNSUMMON),
                Resolve,
                ME.has(Zone::Hand, MAGMASAUR, 1),
                ME.life(17),
                THEM.life(17),
            ]),
    ];
}
