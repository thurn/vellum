// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Priest {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}{W}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 1fa95593b679: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianPriest
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
