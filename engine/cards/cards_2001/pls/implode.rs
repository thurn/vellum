// Generated from the card store by `just card header`: notes go below the end marker.
//! Implode {4}{R}
//! Sorcery
//!
//! Destroy target land.
//! Draw a card.
// End of the generated card header.
// Phase draft 5a4c94e428e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Implode
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
