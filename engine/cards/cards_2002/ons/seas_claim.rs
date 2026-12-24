// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea's Claim {U}
//! Enchantment — Aura
//!
//! Enchant land (Target a land as you cast this. This card enters attached to that land.)
//! Enchanted land is an Island.
// End of the generated card header.
// Provisional (unread c526f668a00b, rulings, ui): `just set debt` says what is left to settle.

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
