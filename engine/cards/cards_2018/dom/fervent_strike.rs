// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Strike {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike and haste until end of turn.
// End of the generated card header.
// Phase draft 2ebc11ab46a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
