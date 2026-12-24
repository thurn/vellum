// Generated from the card store by `just card header`: notes go below the end marker.
//! Breeding Pit {3}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {B}{B}.
//! At the beginning of your end step, create a 0/1 black Thrull creature token.
// End of the generated card header.
// Phase draft d29be3d59c21: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Breeding Pit
static THRULL: CardDef = Token::ThrullToken.card();

pub static CARD: CardDef =
    Printed::BreedingPit
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}{B}"))),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
                you(),
                &THRULL,
                1,
            )),
        ])
        .card()
        .creating(&[&THRULL]);
