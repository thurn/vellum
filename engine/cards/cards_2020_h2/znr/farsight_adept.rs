// Generated from the card store by `just card header`: notes go below the end marker.
//! Farsight Adept {2}{W}
//! Creature — Kor Wizard, 3/3
//!
//! When this creature enters, you and target opponent each draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarsightAdept
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)]))])
    .card();
