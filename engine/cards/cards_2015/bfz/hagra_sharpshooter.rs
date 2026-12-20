// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagra Sharpshooter {2}{B}
//! Creature — Human Assassin Ally, 2/2
//!
//! {4}{B}: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 9520ee7e1bba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HagraSharpshooter
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
