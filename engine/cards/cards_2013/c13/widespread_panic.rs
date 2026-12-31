// Generated from the card store by `just card header`: notes go below the end marker.
//! Widespread Panic {2}{R}
//! Enchantment
//!
//! Whenever a spell or ability causes its controller to shuffle their library, that player puts a
//! card from their hand on top of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WidespreadPanic
    .abilities(&[
        Ability::triggered(&Trigger::shuffles_by_own(Players::EachPlayer))
            .effect(&put_back(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
