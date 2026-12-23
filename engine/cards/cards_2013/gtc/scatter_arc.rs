// Generated from the card store by `just card header`: notes go below the end marker.
//! Scatter Arc {3}{U}
//! Instant
//!
//! Counter target noncreature spell.
//! Draw a card.
// End of the generated card header.
// Phase draft 03840aad4b3a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScatterArc
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
