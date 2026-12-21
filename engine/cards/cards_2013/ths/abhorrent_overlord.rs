// Generated from the card store by `just card header`: notes go below the end marker.
//! Abhorrent Overlord {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! When this creature enters, create a number of 1/1 black Harpy creature tokens with flying equal
//! to your devotion to black. (Each {B} in the mana costs of permanents you control counts toward
//! your devotion to black.)
//! At the beginning of your upkeep, sacrifice a creature.
// End of the generated card header.
// Phase draft f73524b73287: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Abhorrent Overlord
static HARPY: CardDef = Token::HarpyToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AbhorrentOverlord
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &HARPY,
            Amount::Devotion {
                players: Players::You,
                colors: Colors::BLACK,
            },
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
    ])
    .card()
    .creating(&[&HARPY]);
