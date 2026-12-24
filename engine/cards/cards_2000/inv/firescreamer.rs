// Generated from the card store by `just card header`: notes go below the end marker.
//! Firescreamer {3}{B}
//! Creature — Kavu, 2/2
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 2c9850588ef1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firescreamer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
