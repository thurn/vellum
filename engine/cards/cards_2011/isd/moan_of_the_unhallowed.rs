// Generated from the card store by `just card header`: notes go below the end marker.
//! Moan of the Unhallowed {2}{B}{B}
//! Sorcery
//!
//! Create two 2/2 black Zombie creature tokens.
//! Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 2cbdc4828e6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Moan of the Unhallowed
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::MoanOfTheUnhallowed
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ZOMBIE, 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE]);
