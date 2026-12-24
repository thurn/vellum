// Generated from the card store by `just card header`: notes go below the end marker.
//! Acrobatic Leap {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread eb8e470e41dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcrobaticLeap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 3),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
