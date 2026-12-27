// Generated from the card store by `just card header`: notes go below the end marker.
//! Locket of Yesterdays {1}
//! Artifact
//!
//! Spells you cast cost {1} less to cast for each card with the same name as that spell in your
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocketOfYesterdays
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessPerSameNameInGraveyard {
            whose: Players::You,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOCKET: &str = Card::LocketOfYesterdays;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Locket of Yesterdays lets a second Locket be cast for nothing")
            .battlefield(P0, &[LOCKET])
            .hand(P0, &[LOCKET])
            .graveyard(P0, &[LOCKET])
            .actions(&[ME.casts(LOCKET), Resolve, ME.controls(LOCKET, 2)]),
        // Three cards of the name take {2} off, not the {U}{U}.
        Scenario::new("Locket of Yesterdays reduces only generic mana")
            .battlefield(P0, &[LOCKET, Card::Island, Card::Island])
            .hand(P0, &[Prop::Planeswalker])
            .graveyard(
                P0,
                &[Prop::Planeswalker, Prop::Planeswalker, Prop::Planeswalker],
            )
            .actions(&[
                ME.casts(Prop::Planeswalker),
                Resolve,
                ME.controls(Prop::Planeswalker, 1),
                ME.tapped(Card::Island, 2),
            ]),
    ];
}
