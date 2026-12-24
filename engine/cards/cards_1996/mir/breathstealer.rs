// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathstealer {2}{B}
//! Creature — Nightstalker, 2/2
//!
//! {B}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 64e0ffd59fff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Breathstealer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
