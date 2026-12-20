// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindled Fury {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike until end of turn. (It deals combat damage
//! before creatures without first strike.)
// End of the generated card header.
// Phase draft 600291adc358: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindledFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
