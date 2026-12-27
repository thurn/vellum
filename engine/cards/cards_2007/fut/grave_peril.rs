// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Peril {1}{B}
//! Enchantment
//!
//! When a nonblack creature enters, sacrifice this enchantment. If you do, destroy that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravePeril
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])),
    ))
    .effect(&sequence(&[
        sacrifice(this()),
        if_then(Condition::Did, &destroy(Objects::TriggeredOn)),
    ]))])
    .card();
