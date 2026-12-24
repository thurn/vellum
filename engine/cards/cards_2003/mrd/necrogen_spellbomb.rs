// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Spellbomb {1}
//! Artifact
//!
//! {B}, Sacrifice this artifact: Target player discards a card.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread f51e62375dfa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
