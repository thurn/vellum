// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwrack Harpy {3}{B}
//! Enchantment Creature — Harpy, 3/2
//!
//! Flying
//! At the beginning of combat on your turn, each player mills three cards.
// End of the generated card header.
// Provisional (unread 841ff81cafc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindwrackHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&mill(each_player(), 3)),
    ])
    .card();
