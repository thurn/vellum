// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Unlife {2}{W}
//! Enchantment
//!
//! You don't lose the game for having 0 or less life.
//! As long as you have 0 or less life, all damage is dealt to you as though its source had infect.
//! (Damage is dealt to you in the form of poison counters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianUnlife
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DAMAGE_AS_INFECT),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(0),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
