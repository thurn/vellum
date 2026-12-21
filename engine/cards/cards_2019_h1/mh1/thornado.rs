// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornado {2}{G}
//! Instant
//!
//! Destroy target creature with flying.
//! Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 399ea853ed2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thornado
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{1}{G}")),
    ])
    .card();
