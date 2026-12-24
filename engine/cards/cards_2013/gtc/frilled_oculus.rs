// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Oculus {1}{U}
//! Creature — Homunculus, 1/3
//!
//! {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread a499729f2776, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledOculus
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
