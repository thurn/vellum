// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator of Mysteries {2}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever you cycle or discard another card, scry 1.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread fb8e9aee3421, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuratorOfMysteries
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Discards,
                    vellum_card::Subject::Another(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .effect(&scry(you(), 1)),
        Ability::cycling(mana("{U}")),
    ])
    .card();
