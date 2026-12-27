// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Chimes {4}{U}{U}
//! Creature — Sphinx, 5/6
//!
//! Flying
//! Discard two nonland cards with the same name: Draw four cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheChimes
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::discard_same_name(
            Filter::Not(&Filter::Types(Types::LAND)),
            2,
        )],
    ))
    .effect(&draw(you(), 4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sphinx of the Chimes draws four for two bolts, never two lands")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::SphinxOfTheChimes])
                .hand(
                    P0,
                    &[
                        Card::LightningBolt,
                        Card::LightningBolt,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .library(P0, &[Card::Plains; 4])
                .actions(&[
                    ME.activates(Card::SphinxOfTheChimes, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::LightningBolt, 2),
                    ME.has(Zone::Hand, Card::Mountain, 2),
                    ME.has(Zone::Hand, Card::Plains, 4),
                ]),
        ];
}
