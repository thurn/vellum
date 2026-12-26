// Generated from the card store by `just card header`: notes go below the end marker.
//! Retriever Phoenix {3}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying, haste
//! When this creature enters, if you cast it, learn. (You may reveal a Lesson card you own from
//! outside the game and put it into your hand, or discard a card to draw a card.)
//! As long as this card is in your graveyard, if you would learn, you may instead return this card
//! to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetrieverPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .effect(&learn()),
        Ability::replacing(&Replacement::LEARN_RETURNS_THIS).in_graveyard(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOENIX: &str = Card::RetrieverPhoenix;
    /// "You gain 4 life. Learn."
    const LESSONS: &str = Card::CramSession;

    const BASE: Scenario = Scenario::setup()
        .interaction(&[LESSONS])
        .graveyard(P0, &[PHOENIX])
        .hand(P0, &[LESSONS])
        .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Retriever Phoenix returns instead of a learn")
            .actions(&[
                ME.casts(LESSONS),
                Resolve,
                ME.picks_up_to(PHOENIX),
                ME.controls(PHOENIX, 1),
                ME.has(Zone::Graveyard, PHOENIX, 0),
            ]),
        BASE.titled("Retriever Phoenix may be left in the graveyard")
            .actions(&[
                ME.casts(LESSONS),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
        BASE.titled("Declining Retriever Phoenix leaves the learn to take its usual course")
            .hand(P0, &[LESSONS, Prop::Artifact])
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.casts(LESSONS),
                Resolve,
                ME.done_picking(),
                ME.chooses_number(1),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
    ];
}
