// Generated from the card store by `just card header`: notes go below the end marker.
//! Akron Legionnaire {6}{W}{W}
//! Creature — Giant Soldier, 8/4
//!
//! Except for creatures named Akron Legionnaire and artifact creatures, creatures you control can't
//! attack.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkronLegionnaire
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Not(&Filter::Named("Akron Legionnaire")),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ]))),
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
