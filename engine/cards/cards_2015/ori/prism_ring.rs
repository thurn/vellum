// Generated from the card store by `just card header`: notes go below the end marker.
//! Prism Ring {1}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Whenever you cast a spell of the chosen color, you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismRing
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&gain_life(you(), 1)),
    ])
    .card();
