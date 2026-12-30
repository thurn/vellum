// Generated from the card store by `just card header`: notes go below the end marker.
//! Moxite Refinery {2}
//! Artifact
//!
//! {2}, {T}, Remove X counters from an artifact or creature you control: Choose one. Activate only
//! as a sorcery.
//! • Put X charge counters on target artifact.
//! • Put X +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxiteRefinery
    .abilities(&[Ability::activated_modal(
        Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::remove_x_counters_from_one(Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ])),
            ],
        ),
        &Modal::choose_one(&[
            Mode::new(
                &Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::Charge,
                    count: Amount::X,
                },
                &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
            ),
            Mode::new(
                &Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::X,
                },
                &[TargetSpec::creature()],
            ),
        ]),
    )
    .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REFINERY: &str = Card::MoxiteRefinery;

    pub const SCENARIOS: &[Scenario] = &[
        // Two of the artifact's three counters become +1/+1 counters: X counts one permanent's,
        // not the five that the two permanents have together.
        Scenario::new("X counters come from one permanent")
            .permanents(
                P0,
                &[
                    Permanent::new(REFINERY),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Prop::Artifact).counters(CounterKind::Charge, 3),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2),
                ],
            )
            .actions(&[
                ME.activates(REFINERY, 0),
                // The mode comes before X (see CR 601.2b, which CR 602.2b applies to abilities).
                ME.chooses_number(1),
                ME.deciding(DecisionKind::X, 4),
                ME.x(2),
                ME.chooses(DecisionKind::ChooseObject, Prop::Artifact),
                Resolve,
                ME.counters(Prop::Artifact, CounterKind::Charge, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 4),
                ME.tapped(REFINERY, 1),
            ]),
        // The Refinery may give its own counters, though it is tapped for the same cost.
        Scenario::new("the Refinery's own counters pay for its ability")
            .permanents(
                P0,
                &[
                    Permanent::new(REFINERY).counters(CounterKind::Charge, 2),
                    Permanent::new(Prop::Artifact),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .actions(&[
                ME.activates(REFINERY, 0),
                ME.x(2),
                ME.targets(Prop::Artifact),
                ME.counters(REFINERY, CounterKind::Charge, 0),
                Resolve,
                ME.counters(Prop::Artifact, CounterKind::Charge, 2),
            ]),
        // With no counter anywhere X is 0, and the ability can still be activated.
        Scenario::new("X can be 0")
            .battlefield(P0, &[REFINERY, Prop::Vanilla, Card::Island, Card::Island])
            .actions(&[
                ME.activates(REFINERY, 0),
                ME.chooses_number(1),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
                ME.tapped(REFINERY, 1),
            ]),
    ];
}
