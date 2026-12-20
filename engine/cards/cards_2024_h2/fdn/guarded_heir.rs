// Generated from the card store by `just card header`: notes go below the end marker.
//! Guarded Heir {5}{W}
//! Creature — Human Noble, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, create two 3/3 white Knight creature tokens.
// End of the generated card header.
// Phase draft 0f97998f8497: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Guarded Heir
static KNIGHT: CardDef = Token::KnightToken.card();

pub static CARD: CardDef = Printed::GuardedHeir
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&create_tokens(you(), &KNIGHT, 2))])
    .card()
    .creating(&[&KNIGHT]);
