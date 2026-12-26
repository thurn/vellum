// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Depot
//! Artifact Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast artifact spells or activate
//! abilities of artifacts.
//! Modular 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerDepot
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
        Ability::modular(1),
        Ability::modular_dies(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
