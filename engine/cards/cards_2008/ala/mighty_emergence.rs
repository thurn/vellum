// Generated from the card store by `just card header`: notes go below the end marker.
//! Mighty Emergence {2}{G}
//! Enchantment
//!
//! Whenever a creature you control with power 5 or greater enters, you may put two +1/+1 counters
//! on it.
// End of the generated card header.
// Provisional (unread f4350b32e18d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(5),
    ])),
);

pub static CARD: CardDef = Printed::MightyEmergence
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &add_counters(that_card(), CounterKind::PlusOne, 2),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
