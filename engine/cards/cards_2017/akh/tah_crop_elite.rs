// Generated from the card store by `just card header`: notes go below the end marker.
//! Tah-Crop Elite {3}{W}
//! Creature — Bird Warrior, 2/2
//!
//! Flying
//! You may exert this creature as it attacks. When you do, creatures you control get +1/+1 until
//! end of turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 58e9b349ba92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TahCropElite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
