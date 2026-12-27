// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Forager {R}
//! Creature — Goblin Rogue, 1/1
//!
//! {R}, Sacrifice this creature: Target player shuffles their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartForager
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&shuffle(target_player())),
    ])
    .card();
