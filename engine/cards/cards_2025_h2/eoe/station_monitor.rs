// Generated from the card store by `just card header`: notes go below the end marker.
//! Station Monitor {W}{U}
//! Creature — Lizard Artificer, 2/2
//!
//! Whenever you cast your second spell each turn, create a 1/1 colorless Drone artifact creature
//! token with flying and "This token can block only creatures with flying."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Station Monitor
static DRONE: CardDef = Token::DroneToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::StationMonitor
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&create_tokens(you(), &DRONE, 1))])
    .card()
    .creating(&[&DRONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
