// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Symbiont {4}{U}{B}
//! Creature — Nightmare Horror, 3/3
//!
//! Flying
//! When this creature enters, target opponent discards a card and you draw a card.
// End of the generated card header.
// Provisional (unread c0ed5bfab721, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicSymbiont
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[discard(target_player(), 1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
