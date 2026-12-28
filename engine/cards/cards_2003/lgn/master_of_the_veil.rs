// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Veil {2}{U}{U}
//! Creature — Human Wizard, 2/3
//!
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may turn target creature with a morph ability face
//! down.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfTheVeil
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::HasMorph,
        ])))
        .effect(&may(you(), &turn_face_down(target())))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
