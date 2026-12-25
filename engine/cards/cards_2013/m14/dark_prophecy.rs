// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Prophecy {B}{B}{B}
//! Enchantment
//!
//! Whenever a creature you control dies, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread 91825c809c45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DarkProphecy
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
