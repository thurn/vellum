// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Templar {2}{W}
//! Creature — Human Knight, 2/2
//!
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c15bead646c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenTemplar
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
