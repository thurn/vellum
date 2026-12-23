// Generated from the card store by `just card header`: notes go below the end marker.
//! Exclude {2}{U}
//! Instant
//!
//! Counter target creature spell.
//! Draw a card.
// End of the generated card header.
// Phase draft 60ce4f7d2d79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exclude
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
