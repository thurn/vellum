// Generated from the card store by `just card header`: notes go below the end marker.
//! Army of the Damned {5}{B}{B}{B}
//! Sorcery
//!
//! Create thirteen tapped 2/2 black Zombie creature tokens.
//! Flashback {7}{B}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 10232130b6b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Army of the Damned
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::ArmyOfTheDamned
    .abilities(&[Ability::spell().effect(&create_tapped_tokens(you(), &ZOMBIE, 13))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{B}{B}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE]);
