// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Matrix {4}
//! Artifact
//!
//! {T}: Target creature gets +1/+1 and gains flying, first strike, and trample until end of turn.
// End of the generated card header.
// Provisional (unread 9a0ed1a029c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerMatrix
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::TRAMPLE),
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
