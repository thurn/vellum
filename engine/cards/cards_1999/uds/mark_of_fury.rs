// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of Fury {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has haste.
//! At the beginning of the end step, return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 67d44c065fd0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkOfFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&return_to_hand(this())),
    ])
    .card();
