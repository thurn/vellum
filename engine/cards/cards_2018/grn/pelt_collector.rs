// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelt Collector {G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever another creature you control enters or dies, if that creature's power is greater than
//! this creature's, put a +1/+1 counter on this creature.
//! As long as this creature has three or more +1/+1 counters on it, it has trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ANOTHER_DIES: Trigger =
    Trigger::of(TriggerEvent::Dies, Subject::Another(creature_you_control()));
static ANOTHER_ENTERS_OR_DIES: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(creature_you_control()),
)
.also(&ANOTHER_DIES);
static BIGGER: Condition = Condition::Compare(
    Amount::Power(Objects::TriggeredOn),
    Comparison::MoreThan,
    Amount::Power(Objects::This),
);

pub static CARD: CardDef = Printed::PeltCollector
    .abilities(&[
        Ability::triggered(&ANOTHER_ENTERS_OR_DIES)
            .only_if(&BIGGER)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
