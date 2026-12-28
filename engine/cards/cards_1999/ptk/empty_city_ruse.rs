// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty City Ruse {W}
//! Sorcery
//!
//! Target opponent skips all combat phases of their next turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target opponent skips all combat phases of their next turn."
static NO_COMBATS: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::TakePhase(TurnPhase::Combat),
    when: When::Never,
};

pub static CARD: CardDef = Printed::EmptyCityRuse
    .abilities(&[Ability::spell()
        .target(&const { TargetSpec::opponent() })
        .effect(&change_rule(&NO_COMBATS, Duration::DuringTheirNextTurn))])
    .card();
