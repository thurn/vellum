// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodstoke Howler {5}{R}
//! Creature — Beast, 3/4
//!
//! Morph {6}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, Beast creatures you control get +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 035c79e26f81, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodstokeHowler
    .abilities(
        &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Beast),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{6}{R}")))])
    .card();
