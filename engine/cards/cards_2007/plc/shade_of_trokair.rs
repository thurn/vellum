// Generated from the card store by `just card header`: notes go below the end marker.
//! Shade of Trokair {3}{W}
//! Creature — Shade, 1/2
//!
//! {W}: This creature gets +1/+1 until end of turn.
//! Suspend 3—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with
//! three time counters on it. At the beginning of your upkeep, remove a time counter. When the last
//! is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread c194a9aaa2dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadeOfTrokair
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::suspend(3, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
