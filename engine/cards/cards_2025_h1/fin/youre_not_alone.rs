// Generated from the card store by `just card header`: notes go below the end marker.
//! You're Not Alone {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If you control three or more creatures, it gets
//! +4/+4 until end of turn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::YoureNotAlone
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            THREE_CREATURES,
            &modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
