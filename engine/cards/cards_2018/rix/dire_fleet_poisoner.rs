// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Poisoner {1}{B}
//! Creature — Human Pirate, 2/2
//!
//! Flash
//! Deathtouch
//! When this creature enters, target attacking Pirate you control gets +1/+1 and gains deathtouch
//! until end of turn.
// End of the generated card header.
// Provisional (unread 83005b4f206f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetPoisoner
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
