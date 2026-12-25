// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Bunrei {2}{W}
//! Enchantment
//!
//! When a creature you control dies, sacrifice this enchantment. If you do, create four 1/1
//! colorless Spirit creature tokens.
// End of the generated card header.
// Provisional (unread 345d9940051c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Promise of Bunrei
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::PromiseOfBunrei
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        sacrifice(this()),
        if_then(Condition::Did, &create_tokens(you(), &SPIRIT, 4)),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
