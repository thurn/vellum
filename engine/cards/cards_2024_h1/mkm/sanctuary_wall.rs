// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctuary Wall {1}{W}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {2}{W}, {T}: Tap target creature. You may put a stun counter on it. If you do, put a stun
//! counter on this creature. (If a permanent with a stun counter would become untapped, remove one
//! from it instead.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctuaryWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                may(you(), &add_counters(target(), CounterKind::Stun, 1)),
                if_then(Condition::Did, &add_counters(this(), CounterKind::Stun, 1)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
