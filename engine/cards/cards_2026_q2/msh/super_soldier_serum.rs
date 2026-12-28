// Generated from the card store by `just card header`: notes go below the end marker.
//! Super-Soldier Serum {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has first strike and vigilance, and is a legendary Soldier in
//! addition to its other types.
//! Whenever enchanted creature attacks or blocks, attach any number of target Equipment you control
//! to it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperSoldierSerum
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE)),
                Modification::AddSupertypes(Supertypes::LEGENDARY),
                Modification::AddSubtype(Subtype::Soldier),
            ],
        }),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo).also(
                &Trigger::of(
                    TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                ),
            ),
        )
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]),
        ))
        .effect(&attach(target(), Objects::AttachedTo)),
    ])
    .card();
