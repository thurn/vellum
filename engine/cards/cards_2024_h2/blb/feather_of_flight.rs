// Generated from the card store by `just card header`: notes go below the end marker.
//! Feather of Flight {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+0 and has flying.
// End of the generated card header.
// Provisional (unread 1dcea0813fb1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeatherOfFlight
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
