// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Cobra {1}{G}
//! Creature — Snake, 2/1
//!
//! Landfall — Whenever a land you control enters, add one mana of any color.
// End of the generated card header.
// Provisional (unread 7cea79103706, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LotusCobra
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&add_mana_of_one_color(you(), Amount::Fixed(1)))])
    .card();
