// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexavus {6}
//! Artifact Creature — Construct, 0/0
//!
//! Flying
//! This creature enters with six +1/+1 counters on it.
//! {1}, Remove a +1/+1 counter from this creature: Put a flying counter on another target creature.
//! {1}, Remove a counter from another creature you control: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, CostAction, Measure};

pub static CARD: CardDef = Printed::Hexavus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(6),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&add_counters(target(), CounterKind::Flying, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::Chosen(
                CostAction::RemoveCounter(None),
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    other: true,
                    measure: Measure::Count(1),
                },
            )],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEXAVUS: &str = Card::Hexavus;

    pub const SCENARIOS: &[Scenario] = &[
        // One counter pays, from a creature other than Hexavus.
        Scenario::new("Hexavus takes one counter of another creature and gets a +1/+1 counter")
            .permanents(
                P0,
                &[
                    Permanent::new(HEXAVUS).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2),
                ],
            )
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(HEXAVUS, 2),
                Resolve,
                ME.counters(HEXAVUS, CounterKind::PlusOne, 2),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.tapped(Card::Plains, 1),
            ]),
    ];
}
