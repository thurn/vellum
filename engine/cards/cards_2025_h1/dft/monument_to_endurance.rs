// Generated from the card store by `just card header`: notes go below the end marker.
//! Monument to Endurance {3}
//! Artifact
//!
//! Whenever you discard a card, choose one that hasn't been chosen this turn —
//! • Draw a card.
//! • Create a Treasure token.
//! • Each opponent loses 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static UNCHOSEN: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
        Mode::new(&lose_life(each_opponent(), 3), &[]),
    ],
);

pub static CARD: CardDef = Printed::MonumentToEndurance
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You)).choosing(&UNCHOSEN)])
    .card()
    .creating(&[&TREASURE]);
