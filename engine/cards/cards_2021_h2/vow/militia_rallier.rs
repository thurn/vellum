// Generated from the card store by `just card header`: notes go below the end marker.
//! Militia Rallier {2}{W}
//! Creature — Human Soldier, 3/3
//!
//! This creature can't attack alone.
//! Whenever this creature attacks, untap target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilitiaRallier
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: false,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
