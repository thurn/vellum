// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat Wave {2}{R}
//! Enchantment
//!
//! Cumulative upkeep {R} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Blue creatures can't block creatures you control.
//! Nonblue creatures can't block creatures you control unless their controller pays 1 life for each
//! blocking creature they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatWave
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{R}"))),
        Ability::rule_change(&blocked_by(
            permanents(creature_you_control()),
            BlockedBy::Matching(&Filter::Colors(Colors::BLUE)),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockCostAgainst {
                blockers: permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Colors(Colors::BLUE)),
                ])),
                attackers: &Filter::Whose(&Players::You),
                cost: &CostPart::Life(1),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
