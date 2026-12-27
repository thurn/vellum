// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Warshrieker {3}{R}
//! Creature — Orc Shaman, 3/3
//!
//! Raid — When this creature enters, if you attacked this turn, add {R}{W}{B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduWarshrieker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::AttackedThisTurn(Players::You))
        .effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(1)),
        ]))])
    .card();
