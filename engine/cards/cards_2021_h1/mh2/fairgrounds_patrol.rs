// Generated from the card store by `just card header`: notes go below the end marker.
//! Fairgrounds Patrol {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! {1}{W}, Exile this card from your graveyard: Create a 1/1 colorless Thopter artifact creature
//! token with flying. Activate only as a sorcery.
// End of the generated card header.
// Phase draft f46f2d6397fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fairgrounds Patrol
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FairgroundsPatrol
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
