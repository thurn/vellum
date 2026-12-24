// Generated from the card store by `just card header`: notes go below the end marker.
//! Larger Than Life {1}{G}
//! Sorcery
//!
//! Target creature gets +4/+4 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread e0f0d6c1b3b4, rulings, ui): `just set debt` says what is left to settle.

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
