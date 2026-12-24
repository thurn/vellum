// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisper of the Dross {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. Proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 728d2d3d27de, rulings, ui): `just set debt` says what is left to settle.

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
