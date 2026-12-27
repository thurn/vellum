// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Presence {1}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, draw a card.
//! Enchanted land is every basic land type in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EVERY_BASIC_LAND_TYPE: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::AddEveryBasicLandType],
};

pub static CARD: CardDef = Printed::NyleasPresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&EVERY_BASIC_LAND_TYPE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
