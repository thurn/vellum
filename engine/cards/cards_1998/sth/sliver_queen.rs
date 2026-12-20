// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Queen {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 7/7
//!
//! {2}: Create a 1/1 colorless Sliver creature token.
// End of the generated card header.
// Phase draft 756b3f1d082c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sliver Queen
static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef = Printed::SliverQueen
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&create_tokens(you(), &SLIVER, 1)),
    ])
    .card()
    .creating(&[&SLIVER]);
