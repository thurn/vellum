// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Mark {2}{G}
//! Sorcery
//!
//! Target creature blocks this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature blocks this turn if able."
static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CullingMark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn))])
    .card();
