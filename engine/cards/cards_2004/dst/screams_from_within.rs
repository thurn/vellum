// Generated from the card store by `just card header`: notes go below the end marker.
//! Screams from Within {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1.
//! When enchanted creature dies, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamsFromWithin
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_battlefield(Objects::Matching(
            &this_card_in_graveyard(),
            Filter::Owned(&Players::You),
        ))),
    ])
    .card();
