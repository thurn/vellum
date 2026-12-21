// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Thoughts {4}{W}
//! Instant
//!
//! Exile target attacking creature.
//! Draw a card.
// End of the generated card header.
// Phase draft 91dd8080391f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondThoughts
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[exile(target()), draw(you(), 1)]))])
    .card();
