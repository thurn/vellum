// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaver of Lies {5}{U}{U}
//! Creature — Beast, 4/4
//!
//! Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, turn any number of target creatures with morph abilities
//! other than this creature face down.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaverOfLies
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::HasMorph]),
            )
            .other(),
        )
        .effect(&turn_face_down(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
