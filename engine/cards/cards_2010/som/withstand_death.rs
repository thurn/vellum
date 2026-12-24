// Generated from the card store by `just card header`: notes go below the end marker.
//! Withstand Death {G}
//! Instant
//!
//! Target creature gains indestructible until end of turn. (Damage and effects that say "destroy"
//! don't destroy it. If its toughness is 0 or less, it still dies.)
// End of the generated card header.
// Provisional (unread 9de12d194fb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WithstandDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
