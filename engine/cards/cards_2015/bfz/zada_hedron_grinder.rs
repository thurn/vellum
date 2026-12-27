// Generated from the card store by `just card header`: notes go below the end marker.
//! Zada, Hedron Grinder {3}{R}
//! Legendary Creature — Goblin Ally, 3/3
//!
//! Whenever you cast an instant or sorcery spell that targets only Zada, copy that spell for each
//! other creature you control that the spell could target. Each copy targets a different one of
//! those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AIMED_HERE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Other(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ]))),
});

pub static CARD: CardDef = Printed::ZadaHedronGrinder
    .abilities(&[Ability::triggered(&AIMED_HERE).effect(&COPY)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
