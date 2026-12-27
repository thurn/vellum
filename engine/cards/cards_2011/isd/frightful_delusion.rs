// Generated from the card store by `just card header`: notes go below the end marker.
//! Frightful Delusion {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}. That player discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrightfulDelusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{1}")),
            discard(controller_of(target()), 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
