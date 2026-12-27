// Generated from the card store by `just card header`: notes go below the end marker.
//! Where Ancients Tread {4}{R}
//! Enchantment
//!
//! Whenever a creature you control with power 5 or greater enters, you may have this enchantment
//! deal 5 damage to any target.
// End of the generated card header.
// Provisional (unread 2db81438f0cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(5),
    ])),
);

pub static CARD: CardDef = Printed::WhereAncientsTread
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&may(you(), &deal_damage_to_any_target(5)))])
    .card();
