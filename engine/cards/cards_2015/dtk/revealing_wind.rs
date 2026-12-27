// Generated from the card store by `just card header`: notes go below the end marker.
//! Revealing Wind {2}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn. You may look at each face-down creature
//! that's attacking or blocking.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::attacking_or_blocking;

pub static CARD: CardDef = Printed::RevealingWind
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        may(
            you(),
            &look_at(
                you(),
                permanents(Filter::All(&[Filter::FaceDown, attacking_or_blocking()])),
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
