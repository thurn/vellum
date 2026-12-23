// Generated from the card store by `just card header`: notes go below the end marker.
//! Fancy Footwork {2}{W}
//! Instant — Lesson
//!
//! Untap one or two target creatures. They each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FancyFootwork
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
