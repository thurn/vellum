// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Servant {3}{B}
//! Creature — Zombie, 3/2
//!
//! When this creature enters, create a 2/2 black Zombie creature token for each card named Undead
//! Servant in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Undead Servant
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::UndeadServant
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &ZOMBIE,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Named("Undead Servant"),
        )),
        Arrival::NONE,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&ZOMBIE]);
