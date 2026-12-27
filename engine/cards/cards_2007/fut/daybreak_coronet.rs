// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Coronet {W}{W}
//! Enchantment — Aura
//!
//! Enchant creature with another Aura attached to it
//! Enchanted creature gets +3/+3 and has first strike, vigilance, and lifelink. (Damage dealt by
//! the creature also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaybreakCoronet
    .abilities(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnchantedByAnother]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(
                    Keywords::FIRST_STRIKE
                        .union(Keywords::VIGILANCE)
                        .union(Keywords::LIFELINK),
                ),
            ],
        }),
    ])
    .card();
