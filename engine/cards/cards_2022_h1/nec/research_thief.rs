// Generated from the card store by `just card header`: notes go below the end marker.
//! Research Thief {4}{U}
//! Artifact Creature — Moonfolk Wizard, 3/3
//!
//! Flash
//! Flying
//! Whenever an artifact creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread e5dc86c0c84c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ResearchThief
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();
