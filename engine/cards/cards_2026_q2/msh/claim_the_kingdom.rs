// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim the Kingdom {1}{G}
//! Enchantment — Plan
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you
//! control and a plan counter on this enchantment.
//! When the fourth plan counter is put on this enchantment, sacrifice it. When you do, put an
//! indestructible counter on target creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ClaimTheKingdom
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                add_counters(this(), CounterKind::Plan, 1),
            ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            4,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Indestructible, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
