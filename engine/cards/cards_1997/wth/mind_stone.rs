// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Stone {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 171e30aa3a06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindStone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
