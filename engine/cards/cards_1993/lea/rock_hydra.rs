// Generated from the card store by `just card header`: notes go below the end marker.
//! Rock Hydra {X}{R}{R}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! For each 1 damage that would be dealt to this creature, if it has a +1/+1 counter on it, remove
//! a +1/+1 counter from it and prevent that 1 damage.
//! {R}: Prevent the next 1 damage that would be dealt to this creature this turn.
//! {R}{R}{R}: Put a +1/+1 counter on this creature. Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::replacing(&Replacement::prevents_one_damage_per_counter_removed(
            CounterKind::PlusOne,
        )),
        Ability::activated(Cost::mana(mana("{R}")))
            .effect(&prevent_next_damage(Recipients::Permanents(this()), 1)),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
