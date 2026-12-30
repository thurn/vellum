// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Lich {3}{B}
//! Creature — Zombie Wizard, 4/1
//!
//! When this creature dies, choose one or more. Each mode must target a different player.
//! • Target opponent sacrifices a creature of their choice.
//! • Target opponent discards two cards.
//! • Target opponent loses 5 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 3),
    &[
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            &[TargetSpec::opponent()],
        ),
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(&lose_life(target_player(), 5), &[TargetSpec::opponent()]),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::VindictiveLich
    .abilities(&[Ability::triggered(&Trigger::DIES).choosing(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
