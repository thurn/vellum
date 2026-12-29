// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindblade Render {1}{B}
//! Creature — Azra Warrior, 1/3
//!
//! Whenever your opponents are dealt combat damage, if any of that damage was dealt by a Warrior,
//! you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR_DEALT: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::Carried,
        Filter::Subtype(Subtype::Warrior),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MindbladeRender
    .abilities(&[Ability::triggered(&Trigger::opponents_hit_together())
        .only_if(&WARRIOR_DEALT)
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
