// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Kavu {4}{G}
//! Creature — Kavu, 3/3
//!
//! {R}: This creature gets +1/+0 until end of turn.
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 58bdfcfdb34e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneKavu
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
