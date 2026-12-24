// Generated from the card store by `just card header`: notes go below the end marker.
//! Inevitable Defeat {1}{R}{W}{B}
//! Instant
//!
//! This spell can't be countered.
//! Exile target nonland permanent. Its controller loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InevitableDefeat
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&sequence(&[
                exile(target()),
                lose_life(controller_of(target()), 3),
                gain_life(you(), 3),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
