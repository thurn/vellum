// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer's Sundial {4}
//! Artifact
//!
//! Landfall — Whenever a land you control enters, you may pay {2}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 4684349f9a29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SeersSundial
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ]))])
    .card();
