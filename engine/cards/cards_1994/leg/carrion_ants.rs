// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Ants {2}{B}{B}
//! Creature — Insect, 0/1
//!
//! {1}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 2cc0ae6b5ea0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionAnts
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
