// Generated from the card store by `just card header`: notes go below the end marker.
//! Zendikar's Roil {3}{G}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, create a 2/2 green Elemental creature token.
// End of the generated card header.
// Provisional (unread d44b4173b0fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Zendikar's Roil
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELEMENTAL: CardDef = Token::ElementalTokenG.card();

pub static CARD: CardDef = Printed::ZendikarsRoil
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .card()
    .creating(&[&ELEMENTAL]);
