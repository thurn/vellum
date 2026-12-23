// Generated from the card store by `just card header`: notes go below the end marker.
//! Clachan Festival {2}{W}
//! Kindred Enchantment — Kithkin
//!
//! When this enchantment enters, create two 1/1 green and white Kithkin creature tokens.
//! {4}{W}: Create a 1/1 green and white Kithkin creature token.
// End of the generated card header.
// Phase draft 716d7e6ea1de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Clachan Festival
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::ClachanFestival
    .abilities(&[
        when_enters(&create_tokens(you(), &KITHKIN, 2)),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&create_tokens(you(), &KITHKIN, 1)),
    ])
    .card()
    .creating(&[&KITHKIN]);
