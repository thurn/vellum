// Generated from the card store by `just card header`: notes go below the end marker.
//! Kranioceros {4}{R}
//! Creature — Beast, 5/2
//!
//! {1}{W}: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 069fee064ed8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kranioceros
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
