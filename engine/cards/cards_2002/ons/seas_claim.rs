// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea's Claim {U}
//! Enchantment — Aura
//!
//! Enchant land (Target a land as you cast this. This card enters attached to that land.)
//! Enchanted land is an Island.
// End of the generated card header.
// Phase draft c526f668a00b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasClaim
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
        }),
    ])
    .card();
