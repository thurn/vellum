// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Provisioner {3}{G}
//! Creature — Human Scout, 3/3
//!
//! Trample
//! When this creature enters, another target Human you control gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft a5925002304a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidProvisioner
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
