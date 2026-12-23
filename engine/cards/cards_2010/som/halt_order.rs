// Generated from the card store by `just card header`: notes go below the end marker.
//! Halt Order {2}{U}
//! Instant
//!
//! Counter target artifact spell.
//! Draw a card.
// End of the generated card header.
// Phase draft 74b3a75bb0be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaltOrder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
