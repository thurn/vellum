// Generated from the card store by `just card header`: notes go below the end marker.
//! Component Pouch {3}
//! Artifact
//!
//! {T}, Remove a component counter from this artifact: Add two mana of different colors.
//! {T}: Roll a d20.
//! 1—9 | Put a component counter on this artifact.
//! 10—20 | Put two component counters on this artifact.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROLL: Effect = Effect::roll_d(
    20,
    &[
        row(1, 9, &[add_counters(this(), CounterKind::Component, 1)]),
        row(10, 20, &[add_counters(this(), CounterKind::Component, 2)]),
    ],
);

pub static CARD: CardDef = Printed::ComponentPouch
    .abilities(&[
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Component)]),
            &[Term::different_colors(2)],
        ),
        Ability::activated(Cost::TAP).effect(&ROLL),
    ])
    .card();
