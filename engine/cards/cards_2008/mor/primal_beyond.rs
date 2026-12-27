// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Beyond
//! Land
//!
//! As this land enters, you may reveal an Elemental card from your hand. If you don't, this land
//! enters tapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast an Elemental spell or activate an
//! ability of an Elemental.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalBeyond
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Elemental,
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Elemental),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Elemental)),
            rider: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
