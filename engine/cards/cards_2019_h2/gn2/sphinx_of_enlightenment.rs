// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Enlightenment {4}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! When this creature enters, target opponent draws a card and you draw three cards.
// End of the generated card header.
// Provisional (unread 9f69beef01e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfEnlightenment
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(target_player(), 1), draw(you(), 3)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
