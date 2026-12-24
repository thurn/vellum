// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Reaper {2}{B}
//! Creature — Zombie Knight, 3/2
//!
//! Whenever a nontoken creature you control dies, this creature deals 1 damage to you and you draw
//! a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MidnightReaper
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&sequence(&[deal_damage_to(you(), 1), draw(you(), 1)]))])
    .card();
