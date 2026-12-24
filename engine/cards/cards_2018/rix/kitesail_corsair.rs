// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Corsair {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! This creature has flying as long as it's attacking.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitesailCorsair
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Attacking)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
