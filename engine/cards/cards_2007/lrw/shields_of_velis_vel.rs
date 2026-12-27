// Generated from the card store by `just card header`: notes go below the end marker.
//! Shields of Velis Vel {W}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Creatures target player controls get +0/+1 and gain all creature types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldsOfVelisVel
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            &[
                Modification::ModifyPt(0, 1),
                Modification::AddEveryCreatureType,
            ],
            Duration::EndOfTurn,
        ))])
    .card();
