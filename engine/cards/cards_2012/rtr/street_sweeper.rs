// Generated from the card store by `just card header`: notes go below the end marker.
//! Street Sweeper {6}
//! Artifact Creature — Construct, 4/6
//!
//! Whenever this creature attacks, destroy all Auras attached to target land.
// End of the generated card header.
// Provisional (unread 52a90004094a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreetSweeper
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::AttachedTo(&target()),
        ]))))])
    .card();
