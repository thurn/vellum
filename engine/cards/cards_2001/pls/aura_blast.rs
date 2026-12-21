// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Blast {1}{W}
//! Instant
//!
//! Destroy target enchantment.
//! Draw a card.
// End of the generated card header.
// Phase draft 700f80e03cf7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
