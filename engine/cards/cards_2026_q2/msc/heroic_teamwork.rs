// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Teamwork {2}{W}
//! Instant
//!
//! Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 3 or more.)
//! One or two target creatures each get +2/+1 until end of turn. If this spell was cast using
//! teamwork, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroicTeamwork
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            ),
            if_then(Condition::Paid(CastingKind::Teamwork), &draw(you(), 1)),
        ]))])
    .casting(&[CastingOption::Teamwork(3)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
