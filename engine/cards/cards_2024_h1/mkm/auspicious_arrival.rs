// Generated from the card store by `just card header`: notes go below the end marker.
//! Auspicious Arrival {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 059ea41b8689, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::AuspiciousArrival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
