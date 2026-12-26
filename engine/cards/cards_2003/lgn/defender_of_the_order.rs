// Generated from the card store by `just card header`: notes go below the end marker.
//! Defender of the Order {3}{W}
//! Creature — Human Cleric, 2/4
//!
//! Morph {W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, creatures you control get +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 98c45cd2a14a, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefenderOfTheOrder
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        ))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}{W}")))])
    .card();
