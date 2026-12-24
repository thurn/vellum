// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamato Guardian Stance {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Scry 1. (Look at the top card of
//! your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 2dd00f0bfb7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamatoGuardianStance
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
            scry(you(), 1),
        ]))])
    .card();
