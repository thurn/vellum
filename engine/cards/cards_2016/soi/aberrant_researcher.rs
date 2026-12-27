// Generated from the card store by `just card header`: notes go below the end marker.
//! Aberrant Researcher {3}{U}
//! Creature — Human Insect, 3/2
//!
//! Flying
//! At the beginning of your upkeep, mill a card. If an instant or sorcery card was milled this way,
//! transform this creature. (To mill a card, put the top card of your library into your graveyard.)
//!
//! Perfected Form
//! Creature — Insect Horror, 5/4
//!
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AberrantResearcher,
    PrintedShape::AberrantResearcher,
    &[
        Printed::AberrantResearcher
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        mill(you(), 1),
                        if_then(
                            Condition::Compare(
                                Amount::Count(&Objects::Matching(
                                    &Objects::Those,
                                    Filter::AnyOf(&[
                                        Filter::Types(Types::INSTANT),
                                        Filter::Types(Types::SORCERY),
                                    ]),
                                )),
                                Comparison::AtLeast,
                                Amount::Fixed(1),
                            ),
                            &transform(this()),
                        ),
                    ]),
                ),
            ]),
        Printed::PerfectedForm.keywords(Keywords::FLYING),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESEARCHER: &str = Card::AberrantResearcher;

    // The Water Crystal makes an opponent mill five cards instead of one. One instant among
    // them is enough to transform.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Aberrant Researcher transforms when one of several milled cards is an instant",
    )
    .interaction(&[Card::TheWaterCrystal, Card::LightningBolt])
    .battlefield(P0, &[RESEARCHER])
    .battlefield(P1, &[Card::TheWaterCrystal])
    .library(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::LightningBolt,
            Card::Island,
            Card::Island,
        ],
    )
    .library(P1, &[Card::Island; 3])
    .actions(&[
        ME.done_attacking(),
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        ME.has(Zone::Graveyard, Card::LightningBolt, 1),
        ME.pt("Perfected Form", 5, 4),
    ])];
}
