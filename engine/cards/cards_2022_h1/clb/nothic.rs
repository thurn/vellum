// Generated from the card store by `just card header`: notes go below the end marker.
//! Nothic {4}{B}
//! Creature — Horror, 4/3
//!
//! Weird Insight — When this creature dies, roll a d20.
//! 1—9 | You draw a card and you lose 1 life.
//! 10—19 | You draw two cards and you lose 2 life.
//! 20 | You draw seven cards and you lose 7 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nothic
    .flavor_words(&[FlavorWord::new(0, "Weird Insight")])
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[draw(you(), 1), lose_life(you(), 1)]),
            row(10, 19, &[draw(you(), 2), lose_life(you(), 2)]),
            row(20, 20, &[draw(you(), 7), lose_life(you(), 7)]),
        ],
    ))])
    .card();
