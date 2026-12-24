// Generated from the card store by `just card header`: notes go below the end marker.
//! Femeref Enchantress {G}{W}
//! Creature — Human Druid, 1/2
//!
//! Whenever an enchantment is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread 0647bc96e03b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FemerefEnchantress
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::ENCHANTMENT)),
            )
        },
    )
    .effect(&draw(you(), 1))])
    .card();
