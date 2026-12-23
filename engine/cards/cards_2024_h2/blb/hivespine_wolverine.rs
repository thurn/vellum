// Generated from the card store by `just card header`: notes go below the end marker.
//! Hivespine Wolverine {3}{G}{G}
//! Creature — Elemental Wolverine, 5/4
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on target creature you control.
//! • This creature fights target creature token.
//! • Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &add_counters(target(), CounterKind::PlusOne, 1),
        &[TargetSpec::permanent(creature_you_control())],
    ),
    Mode::new(
        &fight(this(), target()),
        &[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Token,
        ]))],
    ),
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        ))],
    ),
]);

pub static CARD: CardDef = Printed::HivespineWolverine
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
