// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision, Synthezoid Avenger {4}
//! Legendary Artifact Creature — Robot Hero, 3/3
//!
//! Flying
//! Whenever a player casts a spell, if it isn't that player's turn, choose one —
//! • Put a +1/+1 counter on Vision.
//! • Vision phases out. (Treat him and anything attached to him as though they don't exist until
//! your next turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
    Mode::new(&phase_out(this()), &[]),
]);

pub static CARD: CardDef = Printed::VisionSynthezoidAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .choosing(&MODAL),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
