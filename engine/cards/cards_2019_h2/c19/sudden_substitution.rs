// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Substitution {2}{U}{U}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Exchange control of target noncreature spell and target creature. Then the spell's controller
//! may choose new targets for it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenSubstitution
    .abilities(&[Ability::split_second()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
