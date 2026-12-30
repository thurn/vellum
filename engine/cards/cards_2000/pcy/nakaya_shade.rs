// Generated from the card store by `just card header`: notes go below the end marker.
//! Nakaya Shade {1}{B}
//! Creature — Shade, 1/1
//!
//! {B}: This creature gets +1/+1 until end of turn unless any player pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NakayaShade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&unless_any(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            each_player(),
            Cost::mana(mana("{2}")),
        )),
    ])
    .card();
