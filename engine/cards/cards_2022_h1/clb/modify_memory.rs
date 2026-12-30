// Generated from the card store by `just card header`: notes go below the end marker.
//! Modify Memory {4}{U}
//! Sorcery
//!
//! Exchange control of two target creatures controlled by different players. If you control neither
//! creature, draw three cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ModifyMemory
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(2, TargetKind::Permanent, creature())
                .different(Quality::Controller),
        )
        .effect(&sequence(&[
            exchange_control(target(), target()),
            if_then(Condition::ControlsNoneOf(target()), &draw(you(), 3)),
        ]))])
    .card();
