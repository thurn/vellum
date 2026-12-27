// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Unbound {4}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, put a lore counter on this enchantment, then draw a card for
//! each lore counter on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindUnbound
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Lore, 1),
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Lore),
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
