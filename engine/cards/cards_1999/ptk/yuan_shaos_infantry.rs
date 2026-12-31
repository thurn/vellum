// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuan Shao's Infantry {3}{R}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature attacks alone, this creature can't be blocked this combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuanShaosInfantry
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(this()),
            when: When::AsUsual,
        },
        Duration::EndOfCombat,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
