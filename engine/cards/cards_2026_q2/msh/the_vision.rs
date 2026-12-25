// Generated from the card store by `just card header`: notes go below the end marker.
//! The Vision {4}
//! Legendary Artifact Creature — Robot Hero, 2/5
//!
//! Flying, vigilance
//! Whenever you cast a noncreature spell, choose one that hasn't been chosen this turn —
//! • Solar Beam — The Vision gains double strike until end of turn.
//! • Density Control — The Vision gains indestructible until end of turn.
//! • Technopathy — Draw a card.
// End of the generated card header.
// Provisional (unread c9ef98101b1b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheVision
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).choosing(&Modal::choose(
            ModeCount::ONE_UNCHOSEN_THIS_TURN,
            &[
                Mode::new(
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                )
                .costed(ManaCost::NONE, Some("Solar Beam")),
                Mode::new(
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                )
                .costed(ManaCost::NONE, Some("Density Control")),
                Mode::new(&draw(you(), 1), &[]).costed(ManaCost::NONE, Some("Technopathy")),
            ],
        )),
    ])
    .card();
