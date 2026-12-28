// Generated from the card store by `just card header`: notes go below the end marker.
//! Seven of Nine {2}{U}{B}
//! Legendary Artifact Creature — Human Scientist, 2/4
//!
//! Whenever you face a dilemma, draw a card. (You face a dilemma as you choose one or more modes
//! for a spell or ability.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SevenOfNine
    .abilities(&[
        Ability::triggered(&const { Trigger::faces_dilemma(Players::You) }).effect(&draw(you(), 1)),
    ])
    .card();
