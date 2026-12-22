// Generated from the card store by `just card header`: notes go below the end marker.
//! Vithian Stinger {2}{R}
//! Creature — Human Shaman, 0/1
//!
//! {T}: This creature deals 1 damage to any target.
//! Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 13f7d4ef8d6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VithianStinger
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::unearth(mana("{1}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
