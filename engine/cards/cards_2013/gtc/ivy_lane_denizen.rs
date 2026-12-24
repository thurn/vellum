// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy Lane Denizen {3}{G}
//! Creature — Elf Warrior, 2/3
//!
//! Whenever another green creature you control enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread e9dea4e5247f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::GREEN),
    ])),
);

pub static CARD: CardDef = Printed::IvyLaneDenizen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
