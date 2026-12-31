// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldier of Fortune {R}
//! Creature — Human Mercenary, 1/1
//!
//! {R}, {T}: Target player shuffles their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldierOfFortune
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&Effect::Shuffle {
                player: target_player(),
            })],
    )
    .card();
