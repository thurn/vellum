// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Parry {1}{W}
//! Instant
//!
//! Prevent all damage one or two target creatures would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulParry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()).range(1, 2))
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::All,
            None,
            PreventSide::By,
            false,
        ))])
    .card();
