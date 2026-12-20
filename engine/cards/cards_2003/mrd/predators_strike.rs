// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator's Strike {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 and gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft fb6f16fe809a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorsStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
