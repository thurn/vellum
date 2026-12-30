// Generated from the card store by `just card header`: notes go below the end marker.
//! Orca, Siege Demon {5}{B}{R}
//! Legendary Creature — Demon, 5/5
//!
//! Trample
//! Whenever another creature dies, put a +1/+1 counter on Orca.
//! When Orca dies, it deals damage equal to its power divided as you choose among any number of
//! targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::OrcaSiegeDemon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target().range(0, u8::MAX))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Power(Objects::This)),
                },
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
