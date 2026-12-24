// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenged Weaponry {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (unread aaae6ac1b47a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengedWeaponry
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
