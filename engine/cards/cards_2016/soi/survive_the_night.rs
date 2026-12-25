// Generated from the card store by `just card header`: notes go below the end marker.
//! Survive the Night {2}{W}
//! Instant
//!
//! Target creature gets +1/+0 and gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread e66b90bccd06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::SurviveTheNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
