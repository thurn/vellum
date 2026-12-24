// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Digging Team {R}
//! Creature — Goblin, 1/1
//!
//! {T}, Sacrifice this creature: Destroy target Wall.
// End of the generated card header.
// Provisional (unread 3c0514ac7f1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinDiggingTeam
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&destroy(target()))])
    .card();
