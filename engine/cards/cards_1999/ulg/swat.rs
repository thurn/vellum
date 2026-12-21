// Generated from the card store by `just card header`: notes go below the end marker.
//! Swat {1}{B}{B}
//! Instant
//!
//! Destroy target creature with power 2 or less.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 5a91f368ae42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Swat
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
