// Generated from the card store by `just card header`: notes go below the end marker.
//! Smokespew Invoker {2}{B}
//! Creature — Zombie Mutant, 3/1
//!
//! {7}{B}: Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Phase draft 7e3ac4b9212b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmokespewInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{B}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
