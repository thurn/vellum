// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Vigil {1}{B}
//! Enchantment
//!
//! Whenever one or more artifact and/or creature cards leave your graveyard during your turn, put a
//! +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranVigil
    .abilities(&[Ability::triggered(
        &Trigger::leaves_graveyard(
            Players::You,
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        )
        .batched(),
    )
    .triggers_while(&Condition::TurnOf(Players::You))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[creature(), yours()]),
    ))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VIGIL: &str = Card::ThranVigil;
    const BEARS: &str = Card::GrizzlyBears;
    const THOPTER: &str = Card::Ornithopter;

    // The Bears leaving the graveyard is the Bears entering, so Panharmonicon doubles it.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Panharmonicon doubles Thran Vigil when a creature returns from the graveyard",
    )
    .interaction(&[Card::Panharmonicon, Card::Reanimate])
    .hand(P0, &[Card::Reanimate])
    .graveyard(P0, &[BEARS])
    .battlefield(P0, &[VIGIL, THOPTER, Card::Panharmonicon, Card::Swamp])
    .library(P0, &[Card::Island])
    .library(P1, &[Card::Island])
    .actions(&[
        ME.casts(Card::Reanimate),
        ME.targets(BEARS),
        Resolve,
        ME.targets(THOPTER),
        ME.targets(THOPTER),
        Resolve,
        Resolve,
        ME.counters(THOPTER, CounterKind::PlusOne, 2),
    ])];
}
