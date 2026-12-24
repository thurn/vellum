// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of the Ancient Wood {2}{G}
//! Enchantment
//!
//! Whenever this enchantment or another enchantment you control enters, you may put a +1/+1 counter
//! on target creature.
// End of the generated card header.
// Provisional (unread 264a84a5338a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OathOfTheAncientWood
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .card();
