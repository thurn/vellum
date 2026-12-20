// Generated from the card store by `just card header`: notes go below the end marker.
//! Plated Rootwalla {4}{G}
//! Creature — Lizard, 3/3
//!
//! {2}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 34e96169ee52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlatedRootwalla
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
