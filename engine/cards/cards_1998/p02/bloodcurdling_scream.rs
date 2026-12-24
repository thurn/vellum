// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcurdling Scream {X}{B}
//! Sorcery
//!
//! Target creature gets +X/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b50b39eeedff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodcurdlingScream
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();
