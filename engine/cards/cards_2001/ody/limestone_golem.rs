// Generated from the card store by `just card header`: notes go below the end marker.
//! Limestone Golem {6}
//! Artifact Creature — Golem, 3/4
//!
//! {2}, Sacrifice this creature: Target player draws a card.
// End of the generated card header.
// Provisional (unread c3b3ff4ce7dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimestoneGolem
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
    ])
    .card();
