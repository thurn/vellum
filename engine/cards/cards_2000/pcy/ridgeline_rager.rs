// Generated from the card store by `just card header`: notes go below the end marker.
//! Ridgeline Rager {2}{R}
//! Creature — Beast, 1/2
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 0eea4ee8d72c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidgelineRager
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
