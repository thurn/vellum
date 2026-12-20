// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Spellbomb {1}
//! Artifact
//!
//! {B}, Sacrifice this artifact: Target player discards a card.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft f51e62375dfa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
