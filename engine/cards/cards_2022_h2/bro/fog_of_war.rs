// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog of War {2}{G}
//! Instant
//!
//! You gain 1 life for each creature on the battlefield. Prevent all combat damage that would be
//! dealt this turn by creatures with power 3 or less.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FogOfWar
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(creature())),
        },
        prevent_damage(
            Recipients::Permanents(permanents(Filter::All(&[creature(), power_at_most(3)]))),
            Prevention::All,
            None,
            PreventSide::By,
            true,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
