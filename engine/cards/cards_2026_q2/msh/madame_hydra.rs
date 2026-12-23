// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Hydra {2}{B}{R}
//! Legendary Creature — Human Villain, 2/3
//!
//! Whenever you cast a Villain spell, create a 2/1 black Villain creature token with menace. (It
//! can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 27488722b9f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Madame Hydra
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::MadameHydra
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Villain),
    ))
    .effect(&create_tokens(you(), &VILLAIN, 1))])
    .card()
    .creating(&[&VILLAIN]);
