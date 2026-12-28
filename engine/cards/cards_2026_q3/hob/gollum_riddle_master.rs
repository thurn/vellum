// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum, Riddle Master {1}{B}
//! Legendary Creature — Halfling Horror, 3/1
//!
//! As Gollum enters, choose odd or even. (Zero is even.)
//! Whenever an opponent casts a spell with mana value of the chosen quality, choose one that hasn't
//! been chosen —
//! • Put a +1/+1 counter on Gollum.
//! • Each opponent loses 2 life and you gain 2 life.
//! • Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RIDDLES: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
        Mode::new(
            &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            &[],
        ),
        Mode::new(&draw(you(), 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::GollumRiddleMaster
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Parity)),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Chosen(ChosenKind::Parity),
        ))
        .choosing(&RIDDLES),
    ])
    .card();
