// Generated from the card store by `just card header`: notes go below the end marker.
//! Larger Than Life {1}{G}
//! Sorcery
//!
//! Target creature gets +4/+4 and gains trample until end of turn.
// End of the generated card header.
// Phase draft e0f0d6c1b3b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LargerThanLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
