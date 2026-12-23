// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Trenches {1}{R}{W}
//! Enchantment
//!
//! {2}, Sacrifice a land: Create two 1/1 red and white Goblin Soldier creature tokens.
// End of the generated card header.
// Phase draft f9d8dace2530: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Trenches
static GOBLIN_SOLDIER: CardDef = Token::GoblinSoldierToken.card();

pub static CARD: CardDef = Printed::GoblinTrenches
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .effect(&create_tokens(you(), &GOBLIN_SOLDIER, 2))])
    .card()
    .creating(&[&GOBLIN_SOLDIER]);
