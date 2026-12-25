// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Servant {2}{U}{U}
//! Creature — Elemental, 3/4
//!
//! {U}: This creature gets +1/-1 until end of turn.
//! {U}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dbc2086b37c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterServant
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
