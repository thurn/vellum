// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Kavu {2}{R}
//! Creature — Kavu, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft e0191c4ce351: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneKavu
    .keywords(Keywords::MENACE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
