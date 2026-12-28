// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabertooth Alley Cat {1}{R}{R}
//! Creature — Cat, 2/1
//!
//! This creature attacks each combat if able.
//! {1}{R}: Creatures without defender can't block this creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabertoothAlleyCat
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::Matching(&Filter::Not(&Filter::Keywords(Keywords::DEFENDER))),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
