// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Baboons {3}{R}
//! Creature — Monkey, 2/2
//!
//! When this creature enters, destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread 19a7f864c9a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousBaboons
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
