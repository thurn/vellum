// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Mare {2}
//! Artifact Creature — Horse, 1/3
//!
//! As this creature enters, choose a color.
//! Whenever you cast a spell of the chosen color, you gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondMare
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&gain_life(you(), 1)),
    ])
    .card();
