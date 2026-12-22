// Generated from the card store by `just card header`: notes go below the end marker.
//! Spreading Seas {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, draw a card.
//! Enchanted land is an Island.
// End of the generated card header.
// Phase draft cb7c0f531d6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadingSeas
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
        }),
    ])
    .card();
