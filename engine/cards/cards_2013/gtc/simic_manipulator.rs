// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Manipulator {1}{U}{U}
//! Creature — Mutant Wizard, 0/1
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! {T}, Remove one or more +1/+1 counters from this creature: Gain control of target creature with
//! power less than or equal to the number of +1/+1 counters removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicManipulator
    .abilities(&[
        Ability::evolve(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_any_number(CounterKind::PlusOne),
        ]))
        .x_not_zero()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MANIPULATOR: &str = Card::SimicManipulator;

    pub const SCENARIOS: &[Scenario] = &[
        // Ornithopter has power 0, so removing no counter would be enough to take it.
        Scenario::new("One of two counters is removed for a creature with power 0")
            .permanents(
                P0,
                &[Permanent::new(MANIPULATOR).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[Prop::ColorlessCreature])
            .actions(&[
                ME.activates(MANIPULATOR, 1),
                // One or two, and never none.
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.tapped(MANIPULATOR, 1),
                ME.counters(MANIPULATOR, CounterKind::PlusOne, 1),
                Resolve,
                ME.counters(MANIPULATOR, CounterKind::PlusOne, 1),
                ME.controls(Prop::ColorlessCreature, 1),
            ]),
    ];
}
