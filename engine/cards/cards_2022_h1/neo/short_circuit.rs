// Generated from the card store by `just card header`: notes go below the end marker.
//! Short Circuit {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets -3/-0 and loses flying.
// End of the generated card header.
// Provisional (unread 716bd44216f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShortCircuit
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(-3, 0),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        })
        .joined(&[vellum_card::Join::And]),
    ])
    .card();
