// Generated from the card store by `just card header`: notes go below the end marker.
//! Serrated Arrows {4}
//! Artifact
//!
//! This artifact enters with three arrowhead counters on it.
//! At the beginning of your upkeep, if there are no arrowhead counters on this artifact, sacrifice
//! it.
//! {T}, Remove an arrowhead counter from this artifact: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_ARROWHEADS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Arrowhead),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::SerratedArrows
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Arrowhead,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&NO_ARROWHEADS)
            .effect(&sacrifice(this())),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Arrowhead),
        ]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
