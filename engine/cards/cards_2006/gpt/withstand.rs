// Generated from the card store by `just card header`: notes go below the end marker.
//! Withstand {2}{W}
//! Instant
//!
//! Prevent the next 3 damage that would be dealt to any target this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Withstand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            prevent_next_damage_to_any_target(3),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
