// Generated from the card store by `just card header`: notes go below the end marker.
//! Agents of HYDRA {1}{B}
//! Creature — Human Spy Villain, 1/1
//!
//! When this creature dies, create a 2/1 black Villain creature token with menace. (It can't be
//! blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft e1c216a78746: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Agents of HYDRA
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::AgentsOfHydra
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &VILLAIN, 1))])
    .card()
    .creating(&[&VILLAIN]);
