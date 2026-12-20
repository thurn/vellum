// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Skyward Eye {1}{W}
//! Creature — Human Knight, 2/2
//!
//! {3}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft f7ea7aeb6e3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheSkywardEye
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
