// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of the Blood Rite {3}{B}{B}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, create a 5/5 black Demon creature token with flying.
//! At the beginning of your upkeep, you lose 2 life.
// End of the generated card header.
// Phase draft fe9d5ec17710: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Priest of the Blood Rite
static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PriestOfTheBloodRite
    .abilities(&[
        when_enters(&create_tokens(you(), &DEMON, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .card()
    .creating(&[&DEMON]);
