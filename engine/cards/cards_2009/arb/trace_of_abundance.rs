// Generated from the card store by `just card header`: notes go below the end marker.
//! Trace of Abundance {R/W}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has shroud. (It can't be the target of spells or abilities.)
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (unread 6d2ccb87e6a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraceOfAbundance
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(1))),
    ])
    .card();
