// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Locket {3}
//! Artifact
//!
//! {T}: Add {W} or {B}.
//! {W/B}{W/B}{W/B}{W/B}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W/B}{W/B}{W/B}{W/B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
