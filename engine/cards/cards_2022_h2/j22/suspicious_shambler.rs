// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspicious Shambler {3}{B}
//! Creature — Zombie, 4/2
//!
//! {4}{B}{B}, Exile this card from your graveyard: Create two 2/2 black Zombie creature tokens.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft ae9f54535845: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Suspicious Shambler
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::SuspiciousShambler
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}{B}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &ZOMBIE, 2))])
    .card()
    .creating(&[&ZOMBIE]);
