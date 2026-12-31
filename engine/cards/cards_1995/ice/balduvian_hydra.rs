// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Hydra {X}{R}{R}
//! Creature — Hydra, 0/1
//!
//! This creature enters with X +1/+0 counters on it.
//! Remove a +1/+0 counter from this creature: Prevent the next 1 damage that would be dealt to it
//! this turn.
//! {R}{R}{R}: Put a +1/+0 counter on this creature. Activate only during your upkeep.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOnePlusZero,
            &Amount::X,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::PlusOnePlusZero,
        )]))
        .effect(&prevent_next_damage(Recipients::Permanents(this()), 1)),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&add_counters(this(), CounterKind::PlusOnePlusZero, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
