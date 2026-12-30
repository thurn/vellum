// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of Succession {3}{U}
//! Sorcery
//!
//! Choose left or right. Starting with you and proceeding in the chosen direction, each player
//! chooses a creature controlled by the next player in that direction. Each player gains control of
//! the creature they chose.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::OrderOfSuccession
    .abilities(&[Ability::spell().effect(&one_of(&[
        claim_from_next(true, CREATURE),
        claim_from_next(false, CREATURE),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
