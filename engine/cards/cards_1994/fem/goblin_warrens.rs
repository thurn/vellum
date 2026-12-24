// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Warrens {2}{R}
//! Enchantment
//!
//! {2}{R}, Sacrifice two Goblins: Create three 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread d36c895ec67d, rulings, ui): `just set debt` says what is left to settle.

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
