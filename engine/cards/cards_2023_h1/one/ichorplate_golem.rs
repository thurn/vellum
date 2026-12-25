// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichorplate Golem {3}
//! Artifact Creature — Phyrexian Golem, 2/3
//!
//! Whenever a creature you control enters, if it has one or more oil counters on it, put an oil
//! counter on it.
//! Creatures you control with oil counters on them get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorplateGolem
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            with_counter(CounterKind::Oil),
        ))
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::Oil, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::Oil),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
