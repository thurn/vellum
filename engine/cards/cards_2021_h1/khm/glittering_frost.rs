// Generated from the card store by `just card header`: notes go below the end marker.
//! Glittering Frost {2}{G}
//! Snow Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is snow.
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXTRA_ANY_COLOR: ManaChange = ManaChange::Adds {
    tapped: Tapped::AttachedTo,
    added: Added::AnyColor(1),
    produced: None,
};

pub static CARD: CardDef = Printed::GlitteringFrost
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddSupertypes(Supertypes::SNOW)],
        }),
        Ability::mana_change(&EXTRA_ANY_COLOR),
    ])
    .card();
