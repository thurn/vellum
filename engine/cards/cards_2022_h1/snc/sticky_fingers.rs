// Generated from the card store by `just card header`: notes go below the end marker.
//! Sticky Fingers {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has menace and "Whenever this creature deals combat damage to a player,
//! create a Treasure token." (It can't be blocked except by two or more creatures. The token is an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! When enchanted creature dies, draw a card.
// End of the generated card header.
// Provisional (unread b181141469c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::StickyFingers
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::MENACE),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
