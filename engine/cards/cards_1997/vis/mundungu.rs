// Generated from the card store by `just card header`: notes go below the end marker.
//! Mundungu {1}{U}{B}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Counter target spell unless its controller pays {1} and 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mundungu
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::of(mana("{1}"), &[CostPart::Life(1)]),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
