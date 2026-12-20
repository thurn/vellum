// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Sandwalla {G}
//! Creature — Lizard, 1/1
//!
//! {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft f005d8084c04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledSandwalla
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
