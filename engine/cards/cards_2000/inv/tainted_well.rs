// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Well {2}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, draw a card.
//! Enchanted land is a Swamp.
// End of the generated card header.
// Phase draft b0b067a4b032: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedWell
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
        }),
    ])
    .card();
