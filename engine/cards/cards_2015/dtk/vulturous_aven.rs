// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulturous Aven {3}{B}
//! Creature — Bird Shaman, 2/3
//!
//! Flying
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, you draw two cards and you lose 2 life.
// End of the generated card header.
// Provisional (unread c1e1df740956, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulturousAven
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
