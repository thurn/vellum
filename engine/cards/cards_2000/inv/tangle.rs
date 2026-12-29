// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
//! Each attacking creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tangle
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        skip_next_untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
