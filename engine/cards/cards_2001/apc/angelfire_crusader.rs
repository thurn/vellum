// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelfire Crusader {3}{W}
//! Creature — Human Soldier Knight, 2/3
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 7b2d65f2fd8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelfireCrusader
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
