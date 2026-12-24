// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrike Harpy {3}{B}{B}
//! Creature — Harpy, 2/2
//!
//! Flying
//! Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, target opponent sacrifices a creature of
//! their choice.
// End of the generated card header.
// Phase draft 2f2da32325d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrikeHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tribute(2),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::Types(Types::CREATURE),
                1,
            )),
    ])
    .card();
