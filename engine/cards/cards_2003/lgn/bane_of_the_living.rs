// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane of the Living {2}{B}{B}
//! Creature — Insect, 4/3
//!
//! Morph {X}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, all creatures get -X/-X until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaneOfTheLiving
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{X}{B}{B}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
