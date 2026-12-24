// Generated from the card store by `just card header`: notes go below the end marker.
//! Lay Claim {5}{U}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! You control enchanted permanent.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread f5fde25af862, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LayClaim
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
