// Generated from the card store by `just card header`: notes go below the end marker.
//! Guided Strike {1}{W}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 621332004ff9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidedStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
