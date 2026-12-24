// Generated from the card store by `just card header`: notes go below the end marker.
//! Fit of Rage {1}{R}
//! Sorcery
//!
//! Target creature gets +3/+3 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 2a9d3e54ce46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FitOfRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
