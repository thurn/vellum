// Generated from the card store by `just card header`: notes go below the end marker.
//! Vex {2}{U}
//! Instant
//!
//! Counter target spell. That spell's controller may draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vex
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            may(controller_of(target()), &draw(controller_of(target()), 1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
