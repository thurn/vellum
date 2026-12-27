// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaper Parasite {1}{U}{U}
//! Creature — Illusion, 2/3
//!
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature gets +2/-2 or -2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaperParasite
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&one_of(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, -2)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::ModifyPt(-2, 2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
