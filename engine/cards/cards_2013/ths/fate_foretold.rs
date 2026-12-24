// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Foretold {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! When enchanted creature dies, its controller draws a card.
// End of the generated card header.
// Provisional (unread 7ce7512cebe8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateForetold
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&draw(controller_of(that_card()), 1)),
    ])
    .card();
