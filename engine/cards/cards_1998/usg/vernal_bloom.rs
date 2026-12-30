// Generated from the card store by `just card header`: notes go below the end marker.
//! Vernal Bloom {3}{G}
//! Enchantment
//!
//! Whenever a Forest is tapped for mana, its controller adds an additional {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VernalBloom
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::ForItsController(Filter::Subtype(Subtype::Forest)),
        Added::Of(ManaSet::one(ManaColor::Green)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
