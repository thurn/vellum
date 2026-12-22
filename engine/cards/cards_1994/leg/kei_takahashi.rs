// Generated from the card store by `just card header`: notes go below the end marker.
//! Kei Takahashi {2}{G}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! {T}: Prevent the next 2 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Phase draft 8998f7d9a897: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeiTakahashi
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 2))])
    .card();
