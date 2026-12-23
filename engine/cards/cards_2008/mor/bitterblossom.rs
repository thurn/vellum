// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitterblossom {1}{B}
//! Kindred Enchantment — Faerie
//!
//! At the beginning of your upkeep, you lose 1 life and create a 1/1 black Faerie Rogue creature
//! token with flying.
// End of the generated card header.
// Phase draft a17673b4d8aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bitterblossom
static FAERIE_ROGUE: CardDef = Token::FaerieRogueTokenB.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Bitterblossom
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &FAERIE_ROGUE, 1),
        ])),
    ])
    .card()
    .creating(&[&FAERIE_ROGUE]);
