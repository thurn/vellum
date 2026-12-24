// Generated from the card store by `just card header`: notes go below the end marker.
//! Wipe Away {1}{U}{U}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread e02df5553c59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WipeAway
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
