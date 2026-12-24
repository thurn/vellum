// Generated from the card store by `just card header`: notes go below the end marker.
//! Loch Korrigan {3}{B}
//! Creature — Spirit, 1/1
//!
//! {U/B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dfa18dae9d3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LochKorrigan
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
