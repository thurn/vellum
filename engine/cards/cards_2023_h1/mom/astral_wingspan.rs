// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Wingspan {4}{U}
//! Enchantment — Aura
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature gets +2/+2 and has flying.
// End of the generated card header.
// Phase draft 5f4ae9ee140d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstralWingspan
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
