// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Harvester {3}{B}
//! Creature — Elf Shaman, 2/2
//!
//! Whenever a land an opponent controls enters, that player loses 1 life. Put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Provisional (unread 499bc92eaa7a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::NightshadeHarvester
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(Players::ControllerOf(that_card()), 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
