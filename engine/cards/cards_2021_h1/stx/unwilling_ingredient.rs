// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwilling Ingredient {B}
//! Creature — Frog, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread f542ff70711e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnwillingIngredient
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
