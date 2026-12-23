// Generated from the card store by `just card header`: notes go below the end marker.
//! Haste Magic {1}{R}
//! Instant
//!
//! Target creature gets +3/+1 and gains haste until end of turn. Exile the top card of your
//! library. You may play it until your next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HasteMagic
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(3, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
