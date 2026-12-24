// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Shade {B}{B}
//! Creature — Insect Shade, 2/1
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 9bb77f1a7737, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoShade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
