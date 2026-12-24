// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporemound {3}{G}{G}
//! Creature — Fungus, 3/3
//!
//! Landfall — Whenever a land you control enters, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 62a440e1107e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sporemound
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::Sporemound
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
