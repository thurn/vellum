// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Student {3}{B}
//! Creature — Zombie Warlock, 4/2
//!
//! {1}{B}, Exile this card from your graveyard: Create two 1/1 white and black Inkling creature
//! tokens with flying.
// End of the generated card header.
// Phase draft 15f38c374081: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Eternal Student
static INKLING: CardDef = Token::InklingTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EternalStudent
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&create_tokens(you(), &INKLING, 2))])
    .card()
    .creating(&[&INKLING]);
