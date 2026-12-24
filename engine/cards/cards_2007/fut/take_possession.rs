// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Possession {5}{U}{U}
//! Enchantment — Aura
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Enchant permanent
//! You control enchanted permanent.
// End of the generated card header.
// Provisional (unread 857325553332, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakePossession
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::split_second(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
