// Generated from the card store by `just card header`: notes go below the end marker.
//! Anoint {W}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Prevent the next 3 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::Next(3),
            None,
            PreventSide::To,
            false,
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
