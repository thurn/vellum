// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisper of the Dross {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. Proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 728d2d3d27de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperOfTheDross
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            Effect::Proliferate,
        ]))])
    .card();
