// Generated from the card store by `just card header`: notes go below the end marker.
//! Evernight Shade {3}{B}
//! Creature — Shade, 1/1
//!
//! {B}: This creature gets +1/+1 until end of turn.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 696d68039076, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvernightShade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::undying(),
    ])
    .card();
