// Generated from the card store by `just card header`: notes go below the end marker.
//! Inheritance {W}
//! Enchantment
//!
//! Whenever a creature dies, you may pay {3}. If you do, draw a card.
// End of the generated card header.
// Phase draft 9f208574e381: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inheritance
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{3}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
