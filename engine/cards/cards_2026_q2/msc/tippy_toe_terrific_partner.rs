// Generated from the card store by `just card header`: notes go below the end marker.
//! Tippy-Toe, Terrific Partner {3}{G}
//! Legendary Creature — Squirrel Hero, 2/4
//!
//! If you would create one or more tokens, instead create those tokens plus an additional Food
//! token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! At the beginning of your end step, if you gained life this turn, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TippyToeTerrificPartner
    .abilities(&[
        Ability::replacing(&Replacement::plus_token(Players::You, &FOOD)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&FOOD]);
