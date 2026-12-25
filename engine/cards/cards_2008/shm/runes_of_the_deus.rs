// Generated from the card store by `just card header`: notes go below the end marker.
//! Runes of the Deus {4}{R/G}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is red, it gets +1/+1 and has double strike. (It deals both
//! first-strike and regular combat damage.)
//! As long as enchanted creature is green, it gets +1/+1 and has trample.
// End of the generated card header.
// Provisional (unread 523469cb7f01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunesOfTheDeus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::GREEN),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
