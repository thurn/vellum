// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissenter's Deliverance {1}{G}
//! Instant
//!
//! Destroy target artifact.
//! Cycling {G} ({G}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft c4d4ac85fa36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissentersDeliverance
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{G}")),
    ])
    .card();
