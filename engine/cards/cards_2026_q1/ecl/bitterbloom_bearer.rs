// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitterbloom Bearer {B}{B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flash
//! Flying
//! At the beginning of your upkeep, you lose 1 life and create a 1/1 blue and black Faerie creature
//! token with flying.
// End of the generated card header.
// Phase draft 5d10aa98ff83: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bitterbloom Bearer
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BitterbloomBearer
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &FAERIE, 1),
        ])),
    ])
    .card()
    .creating(&[&FAERIE]);
