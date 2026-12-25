// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Scrivener {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! If you would draw a card while you have no cards in hand, instead you draw two cards and you
//! lose 1 life.
// End of the generated card header.
// Provisional (unread 94d6ffe873fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodScrivener
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You))
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .says_you()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[draw(you(), 2), lose_life(you(), 1)]))])
    .card();
