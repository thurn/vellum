// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclops of Eternal Fury {4}{R}{R}
//! Enchantment Creature — Cyclops, 5/3
//!
//! Creatures you control have haste.
// End of the generated card header.
// Provisional (unread c74c5d76934c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopsOfEternalFury
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
