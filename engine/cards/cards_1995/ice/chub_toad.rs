// Generated from the card store by `just card header`: notes go below the end marker.
//! Chub Toad {2}{G}
//! Creature — Frog, 1/1
//!
//! Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 9db72812af23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChubToad
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
