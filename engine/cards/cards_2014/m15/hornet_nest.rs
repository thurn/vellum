// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Nest {2}{G}
//! Creature — Insect, 0/2
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt damage, create that many 1/1 green Insect creature tokens with
//! flying and deathtouch. (Any amount of damage a creature with deathtouch deals to a creature is
//! enough to destroy it.)
// End of the generated card header.
// Phase draft fb850ebc36e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hornet Nest
static INSECT: CardDef = Token::InsectToken
    .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    .card();

pub static CARD: CardDef =
    Printed::HornetNest
        .keywords(Keywords::DEFENDER)
        .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(
            &create_tokens_arriving(you(), &INSECT, Amount::Carried, Arrival::NONE),
        )])
        .card()
        .creating(&[&INSECT]);
