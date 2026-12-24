// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramos, Dragon Engine {6}
//! Legendary Artifact Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you cast a spell, put a +1/+1 counter on Ramos for each of that spell's colors.
//! Remove five +1/+1 counters from Ramos: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Activate only once
//! each turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosDragonEngine
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Times(1, &Amount::ColorsOf(Objects::TriggeredOn)),
            },
        ),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::remove_n(CounterKind::PlusOne, 5)]),
            &[
                Term::of(ManaColor::White, 2),
                Term::of(ManaColor::Blue, 2),
                Term::of(ManaColor::Black, 2),
                Term::of(ManaColor::Red, 2),
                Term::of(ManaColor::Green, 2),
            ],
        )
        .once_each_turn(),
    ])
    .card();
