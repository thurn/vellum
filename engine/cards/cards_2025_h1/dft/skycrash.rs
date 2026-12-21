// Generated from the card store by `just card header`: notes go below the end marker.
//! Skycrash {1}{R}
//! Instant
//!
//! Destroy target artifact.
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f042506e11e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skycrash
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{R}")),
    ])
    .card();
