// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator of Sun's Creation {3}{R}
//! Creature — Human Artificer, 3/3
//!
//! Whenever you discover, discover again for the same value. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuratorOfSunsCreation
    .abilities(&[Ability::triggered(&Trigger::discovers(you()))
        .effect(&discover(Amount::Carried))
        .triggers_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
