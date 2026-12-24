// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterspout Warden {2}{U}
//! Creature — Frog Soldier, 3/2
//!
//! Whenever this creature attacks, if another creature entered the battlefield under your control
//! this turn, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

static ANOTHER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &A_CREATURE,
    another: true,
};

pub static CARD: CardDef = Printed::WaterspoutWarden
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&ANOTHER_ENTERED)
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
