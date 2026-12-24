// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn Aside {U}
//! Instant
//!
//! Counter target spell that targets a permanent you control.
// End of the generated card header.
// Provisional (unread 334d29669ccc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnAside
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                }),
                only: false,
            },
        ))
        .effect(&counter(target()))])
    .card();
