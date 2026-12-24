// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Isolation {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+2 and has protection from black.
//! Madness {W} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 8150ce290edd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfIsolation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            ],
        }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{W}"))])
    .card();
