// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Scales {3}
//! Artifact
//!
//! At the beginning of your upkeep, destroy target nonland permanent with the lowest mana value.
//! (If two or more permanents are tied for lowest, target any one of them.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingScales
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                with_least(Stat::ManaValue, Types::PERMANENT, Types::LAND),
            ])))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCALES: &str = Card::CullingScales;

    /// Player 0's upkeep is about to begin.
    const BASE: Scenario = Scenario::setup().at(1, P1, TurnStep::End);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an artifact land is a land and does not count as the lowest")
            .interaction(&[Card::AncientDen])
            .battlefield(P0, &[SCALES])
            .battlefield(P1, &[Card::AncientDen, Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Battlefield, Card::AncientDen, 1),
                ME.has(Zone::Battlefield, SCALES, 1),
            ]),
        BASE.titled("alone, it destroys itself")
            .battlefield(P0, &[SCALES])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, SCALES, 1),
            ]),
    ];
}
