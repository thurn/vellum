// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullstone Gargoyle {9}
//! Artifact Creature — Gargoyle, 4/5
//!
//! Flying
//! Whenever the first noncreature spell of a turn is cast, counter that spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullstoneGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachPlayer, noncreature()).numbered(CastNumber::InTurnMatching(1)),
    )
    .effect(&counter(Objects::TriggeredOn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARGOYLE: &str = Card::NullstoneGargoyle;
    const REVITALIZE: &str = Card::Revitalize;

    pub const SCENARIOS: &[Scenario] = &[
        // A creature spell is not counted, and a countered spell is.
        Scenario::new("the first noncreature spell of a turn is countered and the second is not")
            .interaction(&[REVITALIZE])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GARGOYLE])
            .battlefield(
                P1,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Prop::GreenCreature, REVITALIZE, REVITALIZE])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                THEM.casts(REVITALIZE),
                stack(2),
                Resolve,
                THEM.life(20),
                THEM.has(Zone::Graveyard, REVITALIZE, 1),
                THEM.casts(REVITALIZE),
                stack(1),
                Resolve,
                THEM.life(23),
            ]),
        // The rulings: the second spell is another player's, cast in response to the trigger.
        Scenario::new("a spell cast in response to the first is safe, whoever casts it")
            .interaction(&[REVITALIZE])
            .battlefield(P0, &[GARGOYLE, Card::Plains, Card::Plains])
            .hand(P0, &[REVITALIZE])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[REVITALIZE])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(REVITALIZE),
                THEM.casts(REVITALIZE),
                // Neither player can respond, so it resolves unasked.
                THEM.life(23),
                stack(2),
                Resolve,
                stack(0),
                ME.life(20),
            ]),
        Scenario::new("a spell cast before Nullstone Gargoyle arrived was the first of the turn")
            .interaction(&[REVITALIZE])
            .battlefield(P0, &[Card::Plains; 13])
            .hand(P0, &[REVITALIZE, GARGOYLE, REVITALIZE])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(REVITALIZE),
                Resolve,
                ME.life(23),
                ME.casts(GARGOYLE),
                Resolve,
                ME.casts(REVITALIZE),
                stack(1),
                Resolve,
                ME.life(26),
            ]),
    ];
}
