// Generated from the card store by `just card header`: notes go below the end marker.
//! Untamed Might {X}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn.
// End of the generated card header.
// Provisional (unread d7123397c627, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntamedMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))])
    .card();
