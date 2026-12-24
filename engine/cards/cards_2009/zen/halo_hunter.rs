// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo Hunter {2}{B}{B}{B}
//! Creature — Demon, 6/3
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! When this creature enters, destroy target Angel.
// End of the generated card header.
// Provisional (unread 50ea5af5e6b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaloHunter
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Angel),
        ))
        .effect(&destroy(target()))])
    .card();
