// Generated from the card store by `just card header`: notes go below the end marker.
//! All-Fates Scroll {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {7}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of differently named
//! lands you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of differently named lands you control".
const NAMES: Amount = Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::AllFatesScroll
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Draw {
                player: you(),
                count: NAMES,
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
