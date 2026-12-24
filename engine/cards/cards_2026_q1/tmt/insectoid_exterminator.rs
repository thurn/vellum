// Generated from the card store by `just card header`: notes go below the end marker.
//! Insectoid Exterminator {2}{B}
//! Creature — Insect Mutant, 2/2
//!
//! Flying
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, scry 1. (Look at the top card of your library. You may put that card on the
//! bottom.)
// End of the generated card header.
// Provisional (unread 2c975c008740, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsectoidExterminator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&scry(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card();
