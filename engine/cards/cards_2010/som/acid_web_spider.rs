// Generated from the card store by `just card header`: notes go below the end marker.
//! Acid Web Spider {3}{G}{G}
//! Creature — Spider, 3/5
//!
//! Reach
//! When this creature enters, you may destroy target Equipment.
// End of the generated card header.
// Phase draft 0fd89bb673b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcidWebSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
