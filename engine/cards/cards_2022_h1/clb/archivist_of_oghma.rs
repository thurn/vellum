// Generated from the card store by `just card header`: notes go below the end marker.
//! Archivist of Oghma {1}{W}
//! Creature — Halfling Cleric, 2/2
//!
//! Flash
//! Whenever an opponent searches their library, you gain 1 life and draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchivistOfOghma
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::searches_library(Players::EachOpponent))
            .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)])),
    ])
    .card();
