// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull's Strength {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread c251bc3f32e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BullsStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
