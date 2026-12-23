// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Training {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+0 and has trample. (It can deal excess combat damage to the player
//! or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft e2bde8caed7c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanTraining
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
