// Generated from the card store by `just card header`: notes go below the end marker.
//! Clout of the Dominus {U/R}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is blue, it gets +1/+1 and has shroud. (It can't be the target of
//! spells or abilities.)
//! As long as enchanted creature is red, it gets +1/+1 and has haste.
// End of the generated card header.
// Provisional (unread 0a1fb898abdd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloutOfTheDominus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLUE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::SHROUD),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .card();
