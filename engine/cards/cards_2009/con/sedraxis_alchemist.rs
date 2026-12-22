// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedraxis Alchemist {2}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! When this creature enters, if you control a blue permanent, return target nonland permanent to
//! its owner's hand.
// End of the generated card header.
// Phase draft 810cf31c9715: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SedraxisAlchemist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLUE),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
