// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Spawn {4}{U}{U}{U}
//! Creature — Spawn, 6/6
//!
//! At the beginning of your upkeep, unless you sacrifice an Island, sacrifice this creature and it
//! deals 6 damage to you.
//! This creature can't be blocked by red creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderSpawn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Island))]),
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[sacrifice(this()), deal_damage_to(you(), 6)]),
            ),
        ])),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::RED)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
