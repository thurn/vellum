// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Replica {3}
//! Artifact Creature — Wizard, 1/4
//!
//! {1}{U}, Sacrifice this creature: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread a47589494f48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
