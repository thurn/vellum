// Generated from the card store by `just card header`: notes go below the end marker.
//! Steeple Creeper {2}{G}
//! Creature — Frog Snake, 4/2
//!
//! {3}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 82e241f75bff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteepleCreeper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
