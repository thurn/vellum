// Generated from the card store by `just card header`: notes go below the end marker.
//! Murasa Ranger {3}{G}
//! Creature — Human Warrior Ranger, 3/3
//!
//! Landfall — Whenever a land you control enters, you may pay {3}{G}. If you do, put two +1/+1
//! counters on this creature.
// End of the generated card header.
// Provisional (unread f5edbf875114, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MurasaRanger
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            may_pay(you(), mana("{3}{G}")),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 2)),
        ]))])
    .card();
