// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Deflection {X}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to you and/or permanents you control this turn. If
//! damage is prevented this way, Divine Deflection deals that much damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineDeflection
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_amount_to_yours_then(&Amount::X, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])
    .card();
