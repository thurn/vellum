// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull's Strength {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn. Untap it.
// End of the generated card header.
// Phase draft c251bc3f32e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
