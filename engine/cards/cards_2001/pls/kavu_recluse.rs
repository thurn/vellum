// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Recluse {2}{R}
//! Creature — Kavu, 2/2
//!
//! {T}: Target land becomes a Forest until end of turn.
// End of the generated card header.
// Provisional (unread 02be02e91ac6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuRecluse
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::FOREST)],
            Duration::EndOfTurn,
        ))])
    .card();
