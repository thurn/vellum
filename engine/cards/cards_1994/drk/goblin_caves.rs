// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Caves {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! As long as enchanted land is a basic Mountain, Goblin creatures get +0/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_MOUNTAIN: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Subtype(Subtype::Mountain),
]);

pub static CARD: CardDef = Printed::GoblinCaves
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(land())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Subtype(Subtype::Goblin)])),
            condition: Some(Condition::Is(Objects::AttachedTo, BASIC_MOUNTAIN)),
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
    ])
    .card();
