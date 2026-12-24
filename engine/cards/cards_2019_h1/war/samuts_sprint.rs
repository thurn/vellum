// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut's Sprint {R}
//! Instant
//!
//! Target creature gets +2/+1 and gains haste until end of turn. Scry 1.
// End of the generated card header.
// Provisional (unread 2b56aa7cc9eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutsSprint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
