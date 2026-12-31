// Generated from the card store by `just card header`: notes go below the end marker.
//! Norwood Warrior {2}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Whenever this creature becomes blocked, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorwoodWarrior
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
