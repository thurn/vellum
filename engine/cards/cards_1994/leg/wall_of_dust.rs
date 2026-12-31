// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Dust {2}{R}
//! Creature — Wall, 1/4
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks a creature, that creature can't attack during its controller's
//! next turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfDust
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::blocks_a(&Filter::Types(Types::CREATURE))).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(Objects::TriggeredOn),
                    when: When::Never,
                },
                Duration::DuringTheirNextTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
