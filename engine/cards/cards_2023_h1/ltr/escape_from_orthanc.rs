// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape from Orthanc {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Untap it.
// End of the generated card header.
// Phase draft 8f18a079f84a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeFromOrthanc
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
