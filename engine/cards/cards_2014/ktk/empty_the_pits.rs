// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty the Pits {X}{X}{B}{B}{B}{B}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Create X tapped 2/2 black Zombie creature tokens.
// End of the generated card header.
// Phase draft 363b3277cd5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Empty the Pits
static ZOMBIE: CardDef = Token::ZombieTokenB22CreatureZombie.card();

pub static CARD: CardDef = Printed::EmptyThePits
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &ZOMBIE,
        Amount::X,
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&ZOMBIE]);
