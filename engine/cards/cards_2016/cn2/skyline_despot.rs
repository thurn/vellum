// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyline Despot {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, you become the monarch.
//! At the beginning of your upkeep, if you're the monarch, create a 5/5 red Dragon creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 7b71fdcd6b55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skyline Despot
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SkylineDespot
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &DRAGON]);
