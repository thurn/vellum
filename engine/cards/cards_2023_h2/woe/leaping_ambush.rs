// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaping Ambush {G}
//! Instant
//!
//! Target creature gets +1/+3 and gains reach until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread aff76e635276, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeapingAmbush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 3),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
