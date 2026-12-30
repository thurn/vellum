// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Ministration {1}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you this turn by a source of your choice. Whenever
//! damage from a black or red source is prevented this way this turn, you gain that much life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteMinistration
    .abilities(&[
        Ability::spell().effect(&prevent_all_from_chosen_source_and_gain_life(
            Colors::BLACK.union(Colors::RED),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
