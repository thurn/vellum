// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Nova {3}{W}{W}
//! Instant
//!
//! Exile target attacking creature and all Equipment attached to it.
// End of the generated card header.
// Provisional (unread b003e28bb387, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulNova
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&exile(Objects::And(
            &target(),
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&target()),
            ])),
        )))])
    .card();
