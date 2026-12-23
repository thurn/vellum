// Generated from the card store by `just card header`: notes go below the end marker.
//! Pavel Maliki {4}{B}{R}
//! Legendary Creature — Human, 5/3
//!
//! {B}{R}: Pavel Maliki gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 243bda55364a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PavelMaliki
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
