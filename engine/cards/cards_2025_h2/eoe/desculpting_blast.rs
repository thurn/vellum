// Generated from the card store by `just card header`: notes go below the end marker.
//! Desculpting Blast {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. If it was attacking, create a 1/1 colorless
//! Drone artifact creature token with flying and "This token can block only creatures with flying."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Desculpting Blast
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

pub static CARD: CardDef = Printed::DesculptingBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Is(target(), Filter::Attacking),
                &create_tokens(you(), &DRONE, 1),
            ),
        ]))])
    .card()
    .creating(&[&DRONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
