// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Scrivener {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! If you would draw a card while you have no cards in hand, instead you draw two cards and you
//! lose 1 life.
// End of the generated card header.
// Provisional (unread 940c33efe00a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodScrivener
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You))
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&sequence(&[draw(you(), 2), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
