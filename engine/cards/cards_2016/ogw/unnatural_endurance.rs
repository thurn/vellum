// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Endurance {B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Target creature gets +2/+0 until end of turn. Regenerate it.
// End of the generated card header.
// Provisional (unread f184eb4e3371, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalEndurance
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            regenerate(target()),
        ]))])
    .card();
