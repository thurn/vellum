// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallic Rebuke {2}{U}
//! Instant
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Counter target spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (unread 45c54d209f96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetallicRebuke
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
