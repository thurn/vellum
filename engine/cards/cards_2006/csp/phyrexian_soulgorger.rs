// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Soulgorger {3}
//! Snow Artifact Creature — Phyrexian Construct, 8/8
//!
//! Cumulative upkeep—Sacrifice a creature. (At the beginning of your upkeep, put an age counter on
//! this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianSoulgorger
    .abilities(&[Ability::cumulative_upkeep(Cost::of_parts(&[
        CostPart::sacrifice(creature()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GORGER: &str = Card::PhyrexianSoulgorger;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("another creature is sacrificed for it")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[GORGER, Prop::Vanilla])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.controls(GORGER, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("with too few creatures for its counters it is sacrificed")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(GORGER).counters(CounterKind::Age, 2)])
            .battlefield(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, GORGER, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
