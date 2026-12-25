// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Oversoul {2}{G/W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is green, it gets +1/+1 and has indestructible. (Damage and
//! effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
//! As long as enchanted creature is white, it gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread 600afa0213bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfTheOversoul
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
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::WHITE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
