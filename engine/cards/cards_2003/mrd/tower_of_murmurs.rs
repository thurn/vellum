// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Murmurs {4}
//! Artifact
//!
//! {8}, {T}: Target player mills eight cards.
// End of the generated card header.
// Provisional (unread f38e27ff1bc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfMurmurs
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 8))],
    )
    .card();
