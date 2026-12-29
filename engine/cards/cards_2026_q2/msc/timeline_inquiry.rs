// Generated from the card store by `just card header`: notes go below the end marker.
//! Timeline Inquiry {3}{U}
//! Instant
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Draw three cards. Then discard a card unless this spell was cast using teamwork.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimelineInquiry
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        if_then(
            Condition::Not(&Condition::Paid(CastingKind::Teamwork)),
            &discard(you(), 1),
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(2)])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
