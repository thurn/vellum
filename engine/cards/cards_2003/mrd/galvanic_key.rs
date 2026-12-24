// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Key {2}
//! Artifact
//!
//! Flash
//! {3}, {T}: Untap target artifact.
// End of the generated card header.
// Provisional (unread 5a6f6c39d870, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicKey
    .keywords(Keywords::FLASH)
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Untap(target()))],
    )
    .card();
