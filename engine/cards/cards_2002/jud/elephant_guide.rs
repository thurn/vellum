// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Guide {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! When enchanted creature dies, create a 3/3 green Elephant creature token.
// End of the generated card header.
// Phase draft a60442a13c70: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elephant Guide
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::ElephantGuide
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &ELEPHANT, 1)),
    ])
    .card()
    .creating(&[&ELEPHANT]);
