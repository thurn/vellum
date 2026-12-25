// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth Guardian {1}{U}
//! Creature — Illusion Warrior, 2/3
//!
//! When this creature becomes the target of a spell, sacrifice it.
//! Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Illusion Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread b804a1b65b71, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LabyrinthGuardian
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sacrifice(this())),
        Ability::embalm(mana("{3}{U}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
