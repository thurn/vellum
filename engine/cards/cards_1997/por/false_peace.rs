// Generated from the card store by `just card header`: notes go below the end marker.
//! False Peace {W}
//! Sorcery
//!
//! Target player skips all combat phases of their next turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player skips all combat phases of their next turn."
static NO_COMBATS: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::TakePhase(TurnPhase::Combat),
    when: When::Never,
};

pub static CARD: CardDef = Printed::FalsePeace
    .abilities(&[Ability::spell()
        .target(&const { TargetSpec::player() })
        .effect(&change_rule(&NO_COMBATS, Duration::DuringTheirNextTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
