// Generated from the card store by `just card header`: notes go below the end marker.
//! Candy Grapple {1}{B}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Target creature gets -3/-3 until end of turn. If this spell was bargained, that creature gets
//! -5/-5 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandyGrapple
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Bargain),
            &modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Bargain])
    .card();
