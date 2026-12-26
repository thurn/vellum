// Generated from the card store by `just card header`: notes go below the end marker.
//! Tooth and Claw {3}{R}
//! Enchantment
//!
//! Sacrifice two creatures: Create a 3/1 red Beast creature token named Carnivore.
// End of the generated card header.
// Provisional (unread d3883cfd17c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tooth and Claw
static CARNIVORE: CardDef = Token::Carnivore.card();

pub static CARD: CardDef = Printed::ToothAndClaw
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
        Filter::Types(Types::CREATURE),
        2,
    )]))
    .effect(&create_tokens(you(), &CARNIVORE, 1))])
    .card()
    .creating(&[&CARNIVORE]);
