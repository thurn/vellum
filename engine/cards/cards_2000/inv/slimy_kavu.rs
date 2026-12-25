// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimy Kavu {2}{R}
//! Creature — Kavu, 2/2
//!
//! {T}: Target land becomes a Swamp until end of turn.
// End of the generated card header.
// Provisional (unread e00479212791, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlimyKavu
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
            Duration::EndOfTurn,
        ))])
    .card();
