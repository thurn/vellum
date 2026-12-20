// Generated from the card store by `just card header`: notes go below the end marker.
//! Wipe Away {1}{U}{U}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft e02df5553c59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WipeAway
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
