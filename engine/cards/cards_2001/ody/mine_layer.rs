// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Layer {3}{R}
//! Creature — Dwarf, 1/1
//!
//! {1}{R}, {T}: Put a mine counter on target land.
//! Whenever a land with a mine counter on it becomes tapped, destroy it.
//! When this creature leaves the battlefield, remove all mine counters from all lands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::Types(Types::LAND));

const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Types(Types::LAND),
    with_counter(CounterKind::Mine),
])));

pub static CARD: CardDef = Printed::MineLayer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&add_counters(target(), CounterKind::Mine, 1)),
        Ability::triggered(&TRIGGER_0).effect(&destroy(that_card())),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: LANDS,
                kind: Some(CounterKind::Mine),
                count: Amount::AllCounters(&LANDS),
                up_to: false,
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
