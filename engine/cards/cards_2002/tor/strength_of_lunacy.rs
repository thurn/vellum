// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Lunacy {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 and has protection from white.
//! Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 61a89015244a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfLunacy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            ],
        }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{B}"))])
    .card();
