// Generated from the card store by `just card header`: notes go below the end marker.
//! Stocking the Pantry {G}
//! Enchantment
//!
//! Whenever you put one or more +1/+1 counters on a creature you control, put a supply counter on
//! this enchantment.
//! {2}, Remove a supply counter from this enchantment: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::StockingThePantry
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::PlusOne),
                    Subject::A(creature_you_control()),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&add_counters(this(), CounterKind::Supply, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::Supply)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
