// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Scrapmelter {3}{R}
//! Creature — Beast, 3/3
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Provisional (unread 0c89ad81c47f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaScrapmelter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
