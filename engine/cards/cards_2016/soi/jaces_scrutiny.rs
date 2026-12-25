// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Scrutiny {1}{U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread 8683f59e2c42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::JacesScrutiny
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
