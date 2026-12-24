// Generated from the card store by `just card header`: notes go below the end marker.
//! Sicken {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 20e4f4fd0f72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sicken
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
