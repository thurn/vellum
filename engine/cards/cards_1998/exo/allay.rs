// Generated from the card store by `just card header`: notes go below the end marker.
//! Allay {1}{W}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Destroy target enchantment.
// End of the generated card header.
// Phase draft 0cb3c8b1ae52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
