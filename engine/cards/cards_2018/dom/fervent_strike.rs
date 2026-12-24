// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Strike {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike and haste until end of turn.
// End of the generated card header.
// Provisional (unread 2ebc11ab46a6, rulings, ui): `just set debt` says what is left to settle.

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
