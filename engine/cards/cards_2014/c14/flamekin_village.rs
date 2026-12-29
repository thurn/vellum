// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamekin Village
//! Land
//!
//! As this land enters, you may reveal an Elemental card from your hand. If you don't, this land
//! enters tapped.
//! {T}: Add {R}.
//! {R}, {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamekinVillage
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Elemental,
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
