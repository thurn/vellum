// Generated from the card store by `just card header`: notes go below the end marker.
//! Steeling Stance {1}{W}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
//! Forecast — {W}, Reveal this card from your hand: Target creature gets +1/+1 until end of turn.
//! (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelingStance
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::forecast(
            mana("{W}"),
            &TargetSpec::creature(),
            &modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
