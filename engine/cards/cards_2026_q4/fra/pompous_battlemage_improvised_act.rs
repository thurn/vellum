// Generated from the card store by `just card header`: notes go below the end marker.
//! Pompous Battlemage {R}
//! Creature — Goblin Sorcerer, 1/1
//!
//! Prowess
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Improvised Act {R}
//! Sorcery
//!
//! You may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PompousBattlemageImprovisedAct,
    PrintedShape::PompousBattlemage,
    &[
        Printed::PompousBattlemage.abilities(&[
            Ability::prowess(),
            Ability::replacing(&Replacement::ENTERS_PREPARED),
        ]),
        Printed::ImprovisedAct.abilities(&[Ability::spell().effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(if_you_do(), &draw(you(), 1)),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::PompousBattlemageImprovisedAct;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Improvised Act discards a card and then draws one")
                .hand(P0, &[CARD_NAME, Card::Plains])
                .battlefield(P0, &[Card::Mountain; 2])
                .library(P0, &[Card::Island])
                .actions(&[
                    ME.casts("Pompous Battlemage"),
                    Resolve,
                    ME.casts_face("Improvised Act", FaceIx::BACK),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Graveyard, Card::Plains, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.pt("Pompous Battlemage", 2, 2),
                ]),
        ];
}
