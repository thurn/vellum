// Generated from the card store by `just card header`: notes go below the end marker.
//! Allay {1}{W}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 0cb3c8b1ae52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Allay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
