// Generated from the card store by `just card header`: notes go below the end marker.
//! Academic Ascent {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains flying until end of turn.
//! Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one,
//! first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademicAscent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            empower_jace(Amount::Fixed(2)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
