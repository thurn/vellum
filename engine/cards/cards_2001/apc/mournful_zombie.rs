// Generated from the card store by `just card header`: notes go below the end marker.
//! Mournful Zombie {2}{B}
//! Creature — Zombie, 2/1
//!
//! {W}, {T}: Target player gains 1 life.
// End of the generated card header.
// Provisional (unread dbe3384512d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MournfulZombie
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&gain_life(target_player(), 1))],
    )
    .card();
