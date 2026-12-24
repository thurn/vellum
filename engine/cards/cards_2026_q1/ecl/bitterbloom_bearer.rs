// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitterbloom Bearer {B}{B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flash
//! Flying
//! At the beginning of your upkeep, you lose 1 life and create a 1/1 blue and black Faerie creature
//! token with flying.
// End of the generated card header.
// Provisional (unread 5d10aa98ff83, rulings, ui): `just set debt` says what is left to settle.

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
