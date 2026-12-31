// Generated from the card store by `just card header`: notes go below the end marker.
//! Flooded Shoreline {U}{U}
//! Enchantment
//!
//! {U}{U}, Return two Islands you control to their owner's hand: Return target creature to its
//! owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return two Islands you control to their owner's hand".
static TWO_ISLANDS: CostPart = CostPart::Chosen(
    CostAction::ReturnToHand,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Subtype(Subtype::Island), yours()]),
        other: false,
        measure: Measure::Count(2),
    },
);

pub static CARD: CardDef = Printed::FloodedShoreline
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}{U}"), &[TWO_ISLANDS]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
