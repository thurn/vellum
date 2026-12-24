// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Web {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 and gains reach until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread ed9958766d69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchsWeb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
