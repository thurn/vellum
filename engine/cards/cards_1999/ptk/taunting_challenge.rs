// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunting Challenge {1}{G}{G}
//! Sorcery
//!
//! All creatures able to block target creature this turn do so.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LURES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBlock(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TauntingChallenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(&LURES, Duration::EndOfTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
