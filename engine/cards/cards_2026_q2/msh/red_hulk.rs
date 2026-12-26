// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Hulk {4}{R}{R}
//! Legendary Creature — Gamma Berserker Villain, 6/7
//!
//! Reach, trample
//! Enrage — Whenever Red Hulk is dealt damage, put a +1/+1 counter on him. When you do, he deals
//! damage equal to the number of +1/+1 counters on him to any other target.
// End of the generated card header.
// Provisional (unread 1047513d841d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RedHulk
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .enrage()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target().other())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();
