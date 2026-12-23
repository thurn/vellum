// Generated from the card store by `just card header`: notes go below the end marker.
//! Downwind Ambusher {3}{B}
//! Creature — Skunk Assassin, 4/2
//!
//! Flash
//! When this creature enters, choose one —
//! • Target creature an opponent controls gets -1/-1 until end of turn.
//! • Destroy target creature an opponent controls that was dealt damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        &[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))],
    ),
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
            Filter::DealtDamageThisTurn,
        ]))],
    ),
]);

pub static CARD: CardDef = Printed::DownwindAmbusher
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
