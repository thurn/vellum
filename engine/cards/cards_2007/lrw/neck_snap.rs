// Generated from the card store by `just card header`: notes go below the end marker.
//! Neck Snap {3}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread a91f839ad7b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeckSnap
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
