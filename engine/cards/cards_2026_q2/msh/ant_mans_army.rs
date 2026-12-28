// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man's Army {2}{G}
//! Creature — Insect, 3/2
//!
//! When this creature enters, create a Food token or a Treasure token. (A Food token is an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life." A Treasure token is an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, TREASURE};

pub static CARD: CardDef = Printed::AntMansArmy
    .abilities(&[when_enters(&Effect::Choice(ChoiceEffect::CreateOneOf {
        tokens: &[&FOOD, &TREASURE],
    }))])
    .card()
    .creating(&[&FOOD, &TREASURE]);
