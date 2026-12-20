// Generated from the card store by `just card header`: notes go below the end marker.
//! Mother Bear {1}{G}
//! Creature — Bear, 2/2
//!
//! {3}{G}{G}, Exile this card from your graveyard: Create two 2/2 green Bear creature tokens.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft 10dc051b28b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mother Bear
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::MotherBear
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{G}{G}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &BEAR, 2))])
    .card()
    .creating(&[&BEAR]);
