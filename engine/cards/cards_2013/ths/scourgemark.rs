// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourgemark {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+0.
// End of the generated card header.
// Provisional (unread 0bec492dea79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scourgemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
