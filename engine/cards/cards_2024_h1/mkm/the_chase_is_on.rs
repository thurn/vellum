// Generated from the card store by `just card header`: notes go below the end marker.
//! The Chase Is On {2}{R}
//! Instant
//!
//! Target creature gets +3/+0 and gains first strike until end of turn. Investigate. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread ffba4bed1a22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::TheChaseIsOn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
