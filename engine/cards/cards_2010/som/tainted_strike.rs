// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Strike {B}
//! Instant
//!
//! Target creature gets +1/+0 and gains infect until end of turn. (It deals damage to creatures in
//! the form of -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Phase draft 691fa9ec5316: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INFECT),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
