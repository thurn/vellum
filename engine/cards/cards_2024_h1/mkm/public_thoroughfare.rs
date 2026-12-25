// Generated from the card store by `just card header`: notes go below the end marker.
//! Public Thoroughfare
//! Land
//!
//! This land enters tapped.
//! When this land enters, sacrifice it unless you tap an untapped artifact or land you control.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "You tap an untapped artifact or land you control."
const TAP_ARTIFACT_OR_LAND: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::LAND)),
            Filter::Whose(&Players::You),
        ]),
        other: false,
        measure: Measure::Count(1),
    },
)]);

pub static CARD: CardDef = Printed::PublicThoroughfare
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&unless(&sacrifice(this()), you(), TAP_ARTIFACT_OR_LAND)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
