// Generated from the card store by `just card header`: notes go below the end marker.
//! Halls of Mist
//! Land
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Creatures that attacked during their controller's last turn can't attack.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallsOfMist
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackedDuringYourLastTurn,
            ]))),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
