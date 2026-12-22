// Generated from the card store by `just card header`: notes go below the end marker.
//! Femeref Enchantress {G}{W}
//! Creature — Human Druid, 1/2
//!
//! Whenever an enchantment is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Phase draft 0647bc96e03b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
