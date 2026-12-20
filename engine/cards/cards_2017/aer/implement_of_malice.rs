// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Malice {2}
//! Artifact
//!
//! {B}, Sacrifice this artifact: Target player discards a card. Activate only as a sorcery.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Phase draft 47689d614350: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfMalice
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
