// Generated from the card store by `just card header`: notes go below the end marker.
//! Fertile Ground {1}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.

use crate::prelude::*;

static EXTRA_ANY_COLOR: ManaChange = ManaChange::Adds {
    tapped: Tapped::AttachedTo,
    added: Added::AnyColor(1),
    produced: None,
};

pub static CARD: CardDef = Printed::FertileGround
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&EXTRA_ANY_COLOR),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
