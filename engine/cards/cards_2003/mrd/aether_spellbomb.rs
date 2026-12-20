// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Spellbomb {1}
//! Artifact
//!
//! {U}, Sacrifice this artifact: Return target creature to its owner's hand.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 21f56c6d573d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
