// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkthicket Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 1fbe77fe44bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkthicketWolf
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
