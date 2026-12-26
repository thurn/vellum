// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia's Midnight Ambush {1}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. If it's night, that creature gets -13/-13 until
//! end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OliviasMidnightAmbush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::ItIs(TimeOfDay::Night),
            &modify(
                target(),
                &[Modification::ModifyPt(-13, -13)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
