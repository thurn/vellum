// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercover Operative {2}{U}{U}
//! Creature — Shapeshifter Rogue, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it enters
//! with a shield counter on it if you control that creature. (If it would be dealt damage or
//! destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercoverOperative
    .abilities(&[Ability::replacing(
        &Replacement::enter_as_copy_with_counter(
            &Filter::Types(Types::CREATURE),
            CounterKind::Shield,
            &yours(),
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
