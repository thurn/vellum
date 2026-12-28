// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Pyromancer {3}{R}
//! Creature — Goblin Wizard, 2/2
//!
//! When this creature enters, Goblin creatures get +3/+0 until end of turn.
//! At the beginning of the end step, destroy all Goblins.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPyromancer
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Goblin),
            ])),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&destroy(permanents(Filter::Subtype(Subtype::Goblin)))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
