// Generated from the card store by `just card header`: notes go below the end marker.
//! Riding Red Hare {2}{W}
//! Sorcery
//!
//! Target creature gets +3/+3 and gains horsemanship until end of turn. (It can't be blocked except
//! by creatures with horsemanship.)
// End of the generated card header.
// Phase draft 7eec5333d16f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidingRedHare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::HORSEMANSHIP),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
