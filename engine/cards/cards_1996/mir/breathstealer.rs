// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathstealer {2}{B}
//! Creature — Nightstalker, 2/2
//!
//! {B}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 64e0ffd59fff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
