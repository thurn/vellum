// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Replica {3}
//! Artifact Creature — Wizard, 1/4
//!
//! {1}{U}, Sacrifice this creature: Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft a47589494f48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
