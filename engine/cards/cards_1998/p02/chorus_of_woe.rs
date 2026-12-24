// Generated from the card store by `just card header`: notes go below the end marker.
//! Chorus of Woe {B}
//! Sorcery
//!
//! Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c284ea864c4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChorusOfWoe
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
