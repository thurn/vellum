// Generated from the card store by `just card header`: notes go below the end marker.
//! Bhaal, Lord of Murder {2}{B}{R}{G}
//! Legendary Creature — God, 4/4
//!
//! As long as your life total is less than or equal to half your starting life total, Bhaal has
//! indestructible.
//! Whenever another nontoken creature you control dies, put a +1/+1 counter on target creature and
//! goad it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever another nontoken creature you control dies".
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::BhaalLordOfMurder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(vellum_card::phrases::IS_AT_MOST_HALF_LIFE),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&YOURS_DIES)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                goad(target()),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
