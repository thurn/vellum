// Generated from the card store by `just card header`: notes go below the end marker.
//! Join the Dance {G}{W}
//! Sorcery
//!
//! Create two 1/1 white Human creature tokens.
//! Flashback {3}{G}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 7998e1b3aa24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Join the Dance
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::JoinTheDance
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &HUMAN, 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{G}{W}"),
        parts: &[],
    }])
    .card()
    .creating(&[&HUMAN]);
