// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverent Howl {2}{B}
//! Instant
//!
//! Choose one —
//! • Target player draws two cards and loses 2 life.
//! • Target creature gets +2/+2 and gains lifelink until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverentHowl
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[draw(target_player(), 2), lose_life(target_player(), 2)]),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
