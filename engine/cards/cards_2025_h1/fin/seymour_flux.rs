// Generated from the card store by `just card header`: notes go below the end marker.
//! Seymour Flux {4}{B}
//! Legendary Creature — Spirit Avatar, 5/5
//!
//! At the beginning of your upkeep, you may pay 1 life. If you do, draw a card and put a +1/+1
//! counter on Seymour Flux.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeymourFlux
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
            if_then(
                if_you_do(),
                &sequence(&[
                    draw(you(), 1),
                    add_counters(this(), CounterKind::PlusOne, 1),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
