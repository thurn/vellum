// Generated from the card store by `just card header`: notes go below the end marker.
//! Protective Response {2}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 71684798f265, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtectiveResponse
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
