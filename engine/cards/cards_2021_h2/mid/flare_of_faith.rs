// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Faith {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's a Human, instead it gets +3/+3 and gains
//! indestructible until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlareOfFaith
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Subtype(Subtype::Human)),
            &modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
