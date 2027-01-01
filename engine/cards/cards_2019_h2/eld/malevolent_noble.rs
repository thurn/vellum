// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Noble {1}{B}
//! Creature — Human Noble, 2/2
//!
//! {2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalevolentNoble
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::All(&[creature(), Filter::ANOTHER]),
        ]))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NOBLE: &str = Card::MalevolentNoble;
    const COATING: &str = Card::LiquimetalCoating;
    const BEARS: &str = Card::GrizzlyBears;

    const TABLE: Scenario = Scenario::setup()
        .interaction(&[COATING])
        .battlefield(P0, &[NOBLE, COATING, BEARS, Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Malevolent Noble that is an artifact can be sacrificed to its own ability")
            .actions(&[
                ME.activates(COATING, 0),
                ME.targets(NOBLE),
                Resolve,
                ME.activates(NOBLE, 0),
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(NOBLE),
                Resolve,
                ME.controls(NOBLE, 0),
                ME.controls(BEARS, 1),
            ]),
        TABLE
            .titled("Malevolent Noble that is no artifact isn't offered to its own ability")
            .actions(&[
                ME.activates(NOBLE, 0),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(BEARS),
                Resolve,
                ME.pt(NOBLE, 3, 3),
            ]),
    ];
}
