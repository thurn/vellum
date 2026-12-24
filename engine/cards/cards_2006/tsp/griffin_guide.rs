// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Guide {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying.
//! When enchanted creature dies, create a 2/2 white Griffin creature token with flying.
// End of the generated card header.
// Provisional (unread ba6a441ef464, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Griffin Guide
static GRIFFIN: CardDef = Token::GriffinToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GriffinGuide
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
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
        .effect(&create_tokens(you(), &GRIFFIN, 1)),
    ])
    .card()
    .creating(&[&GRIFFIN]);
