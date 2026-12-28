// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirk, Man of Action {2}{G}{W}{U}
//! Legendary Creature — Human Officer, 3/3
//!
//! Other Officers, Artificers, Doctors, Pilots, Scientists, and Spacecraft creatures you control
//! get +2/+2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KirkManOfAction
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Officer),
                Filter::Subtype(Subtype::Artificer),
                Filter::Subtype(Subtype::Doctor),
                Filter::Subtype(Subtype::Pilot),
                Filter::Subtype(Subtype::Scientist),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Spacecraft),
                ]),
            ]),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
