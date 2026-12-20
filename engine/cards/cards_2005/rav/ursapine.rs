// Generated from the card store by `just card header`: notes go below the end marker.
//! Ursapine {3}{G}{G}
//! Creature — Beast, 3/3
//!
//! {G}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 2a06df7c2c40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ursapine
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
