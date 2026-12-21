// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingerfling Spider {4}{G}
//! Creature — Spider, 2/5
//!
//! Reach
//! When this creature enters, you may destroy target creature with flying.
// End of the generated card header.
// Phase draft ca541ea7b213: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingerflingSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
