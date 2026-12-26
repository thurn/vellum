// Generated from the card store by `just card header`: notes go below the end marker.
//! Ahn-Crop Champion {2}{G}{W}
//! Creature — Human Warrior, 4/4
//!
//! You may exert this creature as it attacks. When you do, untap all other creatures you control.
//! (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AhnCropChampion
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::Untap(Objects::Other(
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
