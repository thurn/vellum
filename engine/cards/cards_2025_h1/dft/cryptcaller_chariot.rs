// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptcaller Chariot {3}{B}
//! Artifact — Vehicle, 5/5
//!
//! Menace
//! Whenever you discard one or more cards, create that many tapped 2/2 black Zombie creature
//! tokens.
//! Crew 2
// End of the generated card header.
// Phase draft 49110d36beb0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Cryptcaller Chariot
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::CryptcallerChariot
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(
            &create_tokens_arriving(you(), &ZOMBIE, Amount::Carried, Arrival::TAPPED),
        ),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&ZOMBIE]);
