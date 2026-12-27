// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of the Serpent {4}{B}{B}
//! Sorcery
//!
//! Destroy target creature. If that creature had a +1/+1 counter on it, create a 1/1 green Snake
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rite of the Serpent
static SNAKE: CardDef = Token::SnakeTokenG.card();

pub static CARD: CardDef = Printed::RiteOfTheSerpent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::Counters(nth_target(0), CounterKind::PlusOne),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &SNAKE, 1),
            ),
        ]))])
    .card()
    .creating(&[&SNAKE]);
