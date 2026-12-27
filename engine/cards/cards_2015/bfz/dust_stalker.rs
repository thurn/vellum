// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust Stalker {2}{B}{R}
//! Creature — Eldrazi, 5/3
//!
//! Devoid (This card has no color.)
//! Haste
//! At the beginning of each end step, if you control no other colorless creatures, return this
//! creature to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustStalker
    .keywords(Keywords::DEVOID.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colorless,
                ])))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("It returns at an opponent's end step")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::DustStalker])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, Card::DustStalker, 1),
        ])];
}
