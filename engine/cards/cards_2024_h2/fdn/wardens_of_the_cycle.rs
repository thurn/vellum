// Generated from the card store by `just card header`: notes go below the end marker.
//! Wardens of the Cycle {1}{B}{G}{G}
//! Creature — Elf Warlock, 3/4
//!
//! Morbid — At the beginning of your end step, if a creature died this turn, choose one —
//! • You gain 2 life.
//! • You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&gain_life(you(), 2), &[]),
    Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
]);

pub static CARD: CardDef = Printed::WardensOfTheCycle
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .choosing(&MODES),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

