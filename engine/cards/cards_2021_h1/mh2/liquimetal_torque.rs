// Generated from the card store by `just card header`: notes go below the end marker.
//! Liquimetal Torque {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {T}: Target nonland permanent becomes an artifact in addition to its other types until end of
//! turn.
// End of the generated card header.
// Provisional (unread 436e441d7b39, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiquimetalTorque
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddTypes(Types::ARTIFACT)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
