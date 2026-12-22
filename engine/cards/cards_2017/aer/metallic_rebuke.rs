// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallic Rebuke {2}{U}
//! Instant
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Counter target spell unless its controller pays {3}.
// End of the generated card header.
// Phase draft 45c54d209f96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetallicRebuke
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
