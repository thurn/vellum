// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Brood {3}{R}
//! Creature — Elemental, 3/3
//!
//! {R}: Target creature can't be regenerated this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceBrood
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Regenerate(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
