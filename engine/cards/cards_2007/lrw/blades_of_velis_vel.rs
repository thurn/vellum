// Generated from the card store by `just card header`: notes go below the end marker.
//! Blades of Velis Vel {1}{R}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Up to two target creatures each get +2/+0 and gain all creature types until end of turn.
// End of the generated card header.
// Provisional (unread 905d8b0a3b89, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladesOfVelisVel
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddEveryCreatureType,
            ],
            Duration::EndOfTurn,
        ))])
    .card();
