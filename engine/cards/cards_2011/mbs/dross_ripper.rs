// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Ripper {4}
//! Artifact Creature — Phyrexian Dog, 3/3
//!
//! {2}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 0a79752b7977, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossRipper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
