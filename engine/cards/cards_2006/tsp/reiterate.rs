// Generated from the card store by `just card header`: notes go below the end marker.
//! Reiterate {1}{R}{R}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread a3016ef52e2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reiterate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&copy_spell(target()))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
