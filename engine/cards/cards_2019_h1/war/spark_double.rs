// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Double {3}{U}
//! Creature — Illusion, 0/0
//!
//! You may have this creature enter as a copy of a creature or planeswalker you control, except it
//! enters with an additional +1/+1 counter on it if it's a creature, it enters with an additional
//! loyalty counter on it if it's a planeswalker, and it isn't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static NOT_LEGENDARY: CopyException =
    CopyException(&[CopyChange::WithoutSupertypes(Supertypes::LEGENDARY)]);

pub static CARD: CardDef = Printed::SparkDouble
    .abilities(&[Ability::replacing(
        &Replacement::enter_as_copy_with_type_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::You),
            ]),
            Some(ExceptIx::new(0)),
            &[
                (CounterKind::PlusOne, Types::CREATURE),
                (CounterKind::Loyalty, Types::PLANESWALKER),
            ],
        ),
    )])
    .excepts(&[NOT_LEGENDARY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOUBLE: &str = Card::SparkDouble;
    const NARSET: &str = Card::NarsetParterOfVeils;
    const ISAMARU: &str = Card::IsamaruHoundOfKonda;

    const PYROCLASM: &str = Card::Pyroclasm;
    const WRATH: &str = Card::StormsWrath;
    const SHOCK: &str = Card::Shock;

    const LANDS: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        ISAMARU,
        NARSET,
    ];

    // A name finds the first permanent with it, so each scenario removes the original before
    // it reads the counters of the copy.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spark Double copies a legend with one more +1/+1 counter")
            .interaction(&[ISAMARU, NARSET, PYROCLASM])
            .hand(P0, &[DOUBLE, PYROCLASM])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(DOUBLE),
                Resolve,
                ME.picks_up_to(ISAMARU),
                ME.controls(ISAMARU, 2),
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls(ISAMARU, 1),
                ME.counters(ISAMARU, CounterKind::PlusOne, 1),
                ME.pt(ISAMARU, 3, 3),
            ]),
        Scenario::new("Spark Double copies a planeswalker with one more loyalty counter")
            .interaction(&[ISAMARU, NARSET, SHOCK, WRATH])
            .hand(P0, &[DOUBLE, SHOCK, WRATH])
            .battlefield(P0, LANDS)
            .actions(&[
                // The original is down to three, so four damage kills it and leaves the
                // copy two of its six.
                ME.casts(SHOCK),
                ME.targets(NARSET),
                Resolve,
                ME.has_loyalty(NARSET, 3),
                ME.casts(DOUBLE),
                Resolve,
                ME.picks_up_to(NARSET),
                ME.controls(NARSET, 2),
                ME.casts(WRATH),
                Resolve,
                ME.controls(NARSET, 1),
                ME.has_loyalty(NARSET, 2),
            ]),
    ];
}
