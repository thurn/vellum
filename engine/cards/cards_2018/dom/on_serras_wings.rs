// Generated from the card store by `just card header`: notes go below the end marker.
//! On Serra's Wings {3}{W}
//! Legendary Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is legendary, gets +1/+1, and has flying, vigilance, and lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnSerrasWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddSupertypes(Supertypes::LEGENDARY),
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::VIGILANCE)
                        .union(Keywords::LIFELINK),
                ),
            ],
        }),
    ])
    .card();
