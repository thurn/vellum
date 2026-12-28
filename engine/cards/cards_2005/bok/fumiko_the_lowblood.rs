// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumiko the Lowblood {2}{R}{R}
//! Legendary Creature — Human Samurai, 3/2
//!
//! Fumiko has bushido X, where X is the number of attacking creatures. (Whenever this creature
//! blocks or becomes blocked, it gets +X/+X until end of turn.)
//! Creatures your opponents control attack each combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "X is the number of attacking creatures."
const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
])));

static BUSHIDO_X: Effect = Effect::Modify {
    objects: Objects::This,
    modifications: &[Modification::plus_pt_by(&ATTACKERS, &ATTACKERS)],
    duration: Duration::EndOfTurn,
};

pub static CARD: CardDef = Printed::FumikoTheLowblood
    .abilities(&[
        Ability::bushido_x(&BUSHIDO_X),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
