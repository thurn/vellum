// Generated from the card store by `just card header`: notes go below the end marker.
//! Favor of the Overbeing {1}{G/U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is green, it gets +1/+1 and has vigilance.
//! As long as enchanted creature is blue, it gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread 725aeb8fcf44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavorOfTheOverbeing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::GREEN),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLUE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
