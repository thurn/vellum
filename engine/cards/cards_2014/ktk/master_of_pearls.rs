// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Pearls {1}{W}
//! Creature — Human Monk, 2/2
//!
//! Morph {3}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread e77e8effbfff, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfPearls
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}{W}")))])
    .card();
