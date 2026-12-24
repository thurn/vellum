// Generated from the card store by `just card header`: notes go below the end marker.
//! Guidelight Optimizer {1}{U}
//! Artifact Creature — Robot, 2/1
//!
//! {T}: Add {U}. Spend this mana only to cast an artifact spell or activate an ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidelightOptimizer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
