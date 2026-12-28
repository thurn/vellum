// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Strategist {W}
//! Creature — Human Soldier, 1/1
//!
//! Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! When this creature is turned face up, prevent all combat damage non-Soldier creatures would deal
//! this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontlineStrategist
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&prevent_all_combat_damage(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Soldier)),
            ])),
            PreventSide::By,
        )),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
