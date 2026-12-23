// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Spider-Man {W}{U}{B}{R}{G}
//! Legendary Creature — Spider Human Hero, 5/5
//!
//! Flying, first strike, trample, lifelink, haste
//! At the beginning of combat on your turn, other Spiders you control gain flying, first strike,
//! trample, lifelink, and haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicSpiderMan
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE)
            .union(Keywords::LIFELINK)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Spider),
                ]))),
                &[Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::LIFELINK)
                        .union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
