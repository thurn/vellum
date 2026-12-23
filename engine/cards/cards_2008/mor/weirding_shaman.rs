// Generated from the card store by `just card header`: notes go below the end marker.
//! Weirding Shaman {1}{B}
//! Creature — Goblin Shaman, 2/1
//!
//! {3}{B}, Sacrifice a Goblin: Create two 1/1 black Goblin Rogue creature tokens.
// End of the generated card header.
// Phase draft 98d730f9658a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Weirding Shaman
static GOBLIN_ROGUE: CardDef = Token::GoblinRogueToken.card();

pub static CARD: CardDef = Printed::WeirdingShaman
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
    ))
    .effect(&create_tokens(you(), &GOBLIN_ROGUE, 2))])
    .card()
    .creating(&[&GOBLIN_ROGUE]);
