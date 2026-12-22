// Generated from the card store by `just card header`: notes go below the end marker.
//! Feather of Flight {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+0 and has flying.
// End of the generated card header.
// Phase draft 1dcea0813fb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
