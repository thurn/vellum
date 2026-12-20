// Generated from the card store by `just card header`: notes go below the end marker.
//! Acrobatic Leap {W}
//! Instant
//!
//! Target creature gets +1/+3 and gains flying until end of turn. Untap it.
// End of the generated card header.
// Phase draft eb8e470e41dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
