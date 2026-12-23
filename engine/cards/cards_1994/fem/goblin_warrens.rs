// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Warrens {2}{R}
//! Enchantment
//!
//! {2}{R}, Sacrifice two Goblins: Create three 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft d36c895ec67d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Warrens
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinWarrens
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Goblin), 2)],
    ))
    .effect(&create_tokens(you(), &GOBLIN, 3))])
    .card()
    .creating(&[&GOBLIN]);
