// Generated from the card store by `just card header`: notes go below the end marker.
//! Quilled Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! {5}{G}: This creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 1c34885ca4da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuilledWolf
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
