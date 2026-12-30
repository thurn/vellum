// Generated from the card store by `just card header`: notes go below the end marker.
//! Tundra Kavu {2}{R}
//! Creature — Kavu, 2/2
//!
//! {T}: Target land becomes a Plains or an Island until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TundraKavu
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&one_of(&[
            modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::PLAINS)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
